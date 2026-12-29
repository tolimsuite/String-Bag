#pragma once

#include <xtcp/stdafx.h>
#include <xtcp/buf/bufref.h>
#include <xtcp/core/timer.h>
#include <xtcp/core/tfo.h>
#include <deque>
#include <functional>
#include <map>
#include <memory>
#include <mutex>
#include <vector>

namespace xtcp {
    namespace cc {


        struct XtcpCongestionOps;
        struct RateSample;
        struct AckSample;
    }
    namespace core {
        struct XtcpConnCc {
            UInt32  snd_cwnd       = 10;
            UInt32  snd_ssthresh   = 0x7FFFFFFF;
            UInt64  pacing_rate    = 0;
            UInt64  max_pacing_rate = 0xFFFFFFFFFFFFFFFFull;
            UInt64  delivered      = 0;
            UInt64  delivered_mstamp = 0;
            UInt64  lost           = 0;
            UInt32  lost_pkts      = 0;
            UInt64  lsndtime       = 0;
            UInt32  srtt_us        = 0;
            UInt32  mdev_us        = 0;
            UInt32  mss            = 1460;
            UInt32  rtt_min_us     = 0;
            UInt32  rcv_wnd        = 65535;
            UInt32  snd_wnd        = 65535;
            UInt32  inflight       = 0;
            UInt32  app_limited    = 0;
            UInt32  snd_cwnd_cnt   = 0;
            UInt64  delivered_pkts = 0;
            Byte    ca_state = 0;
            UInt32  prior_cwnd = 0;
            UInt32  prior_ssthresh = 0;
            Byte    packet_conservation = 0;
            void*   ca_priv        = NULLPTR;
        };

        inline bool SeqLt(UInt32 a, UInt32 b) noexcept {
            return static_cast<Int32>(a - b) < 0;
        }
        inline bool SeqLe(UInt32 a, UInt32 b) noexcept {
            return a == b || SeqLt(a, b);
        }

        enum class TcpState : Byte {
            kClosed      = 0,
            kListen      = 1,
            kSynSent     = 2,
            kSynRcvd     = 3,
            kEstablished = 4,
            kFinWait1    = 5,
            kFinWait2    = 6,
            kCloseWait   = 7,
            kLastAck     = 8,
            kClosing     = 9,
            kTimeWait    = 10,
        };

        enum TcpFlag : UInt16 {
            kFlagFin  = 0x0001,
            kFlagSyn  = 0x0002,
            kFlagRst  = 0x0004,
            kFlagPsh  = 0x0008,
            kFlagAck  = 0x0010,
            kFlagUrg  = 0x0020,
            kFlagEce  = 0x0040,
            kFlagCwr  = 0x0080,
        };

        struct TcpHdr {
            UInt16 sport   = 0;
            UInt16 dport   = 0;
            UInt32 seq     = 0;
            UInt32 ack     = 0;
            UInt16 flags   = 0;
            UInt16 window  = 0;
            UInt16 checksum = 0;
            UInt16 urgent  = 0;
            Byte    hdr_len = 20;
            UInt16 payload_off = 20;

            bool IsSyn() const noexcept { return 0 != (flags & kFlagSyn); }
            bool IsAck() const noexcept { return 0 != (flags & kFlagAck); }
            bool IsFin() const noexcept { return 0 != (flags & kFlagFin); }
            bool IsRst() const noexcept { return 0 != (flags & kFlagRst); }
            bool IsEce() const noexcept { return 0 != (flags & kFlagEce); }
            bool IsCwr() const noexcept { return 0 != (flags & kFlagCwr); }
            bool IsUrg() const noexcept { return 0 != (flags & kFlagUrg); }
        };

        bool ParseTcp(const Byte* data, UInt32 len, TcpHdr& out) noexcept;

        struct TcpOpts {
            bool    has_wscale  = false;
            Byte    wscale      = 0;
            bool    has_sack    = false;
            bool    has_timestamp = false;
            UInt32  ts_val      = 0;
            UInt32  ts_ecr      = 0;
            bool    has_mss     = false;
            UInt16  mss         = 1460;
            Byte    sack_count  = 0;
            UInt32  sack[4][2]  = { { 0, 0 }, { 0, 0 }, { 0, 0 }, { 0, 0 } };
            bool    has_tfo     = false;
            Byte    tfo_cookie[8] = { 0 };
        };

        bool ParseTcpOpts(const Byte* data, UInt32 len, UInt32 hdr_len, TcpOpts& out) noexcept;

        struct Endpoint {
            Byte    family = 4;
            UInt32  addr[4] = { 0, 0, 0, 0 };
            UInt16  port   = 0;
        };

        typedef std::function<void(buf::BufRef&&)> TxSink;
        typedef std::function<bool(const Byte* data, UInt32 len)> RecvCallback;
        typedef std::function<void(TcpState state)> StateChangeCallback;

        class TcpConn {
        public:
            static constexpr Byte kWindowScaleOffer = 7;

            TcpConn(TcpState state, const Endpoint& local, const Endpoint& remote, UInt32 iss, UInt32 irs, TxSink sink) noexcept;
            virtual ~TcpConn() noexcept;

            bool SetCongestionControl(const char* name) noexcept;

            void OnSegment(const Byte* data, UInt32 len, TimePoint now = 0) noexcept;
            bool SendData(const Byte* data, UInt32 len, TimePoint now) noexcept;
            void Flush(TimePoint now) noexcept;
            void FlushPendingSend(TimePoint now) noexcept;
            UInt32 OnPoll(TimePoint now) noexcept;
            UInt32 PendingSendBytes() const noexcept {
                std::lock_guard<std::recursive_mutex> scope(syncobj_);
                return static_cast<UInt32>(pending_send_.size());
            }
            void Close(TimePoint now = 0) noexcept;
            void Abort() noexcept;
            void SendAck() noexcept;
            void SendSyn() noexcept;
            bool SendSynWithData(const Byte* data, UInt32 len) noexcept;
            void AcceptEarlyData(const Byte* data, UInt32 len) noexcept;
            void ArmWindowUpdateAck(TimePoint now) noexcept;
            void SendSynAck() noexcept;
            static buf::BufRef BuildSynAckPacket(const Endpoint& local, const Endpoint& remote,
                                                 UInt32 cookie, UInt32 ack, Byte wscale,
                                                 const Byte* md5_key = NULLPTR,
                                                 UInt32 md5_key_len = 0) noexcept;
            TimePoint NextRetransmitTime() const noexcept {
                std::lock_guard<std::recursive_mutex> scope(syncobj_);
                return rto_deadline_;
            }
            TimePoint NextAckTime() const noexcept {
                std::lock_guard<std::recursive_mutex> scope(syncobj_);
                return ack_deadline_;
            }

            void SetMd5Key(const Byte* key, UInt32 key_len) noexcept {
                md5_key_len_ = (NULLPTR == key || 0 == key_len) ? 0 : key_len;
                if (0 < md5_key_len_) {
                    md5_key_len_ = (64 < md5_key_len_) ? 64 : md5_key_len_;
                    std::memcpy(md5_key_, key, md5_key_len_);
                }
            }
            bool Md5Enabled() const noexcept { return 0 < md5_key_len_; }
            const Byte* Md5Key() const noexcept { return (0 < md5_key_len_) ? md5_key_ : NULLPTR; }
            UInt32 Md5KeyLen() const noexcept { return md5_key_len_; }
            void SetPeerMss(UInt16 mss) noexcept {




                if (0 == mss) {
                    mss = 536;
                } else if (mss < 256) {
                    mss = 256;
                }
                if (0 < user_mss_ && user_mss_ < mss) {
                    mss = static_cast<UInt16>(user_mss_);
                }
                peer_mss_ = mss;
                cc_.mss = mss;
            }
            UInt16 PeerMss() const noexcept { return peer_mss_; }
            void SetUserMss(UInt32 mss) noexcept { user_mss_ = mss; }
            UInt32 UserMss() const noexcept { return user_mss_; }
            static bool VerifyMd5Segment(const Byte* key, UInt32 key_len,
                                         const Endpoint& local, const Endpoint& remote,
                                         Byte* t, UInt32 tcp_len) noexcept;
            void OnMtuReduced(UInt16 next_hop_mtu) noexcept {
                std::lock_guard<std::recursive_mutex> scope(syncobj_);


                UInt32 new_mss = (next_hop_mtu > 40) ? (next_hop_mtu - 40) : 256;
                if (new_mss < 256) {
                    new_mss = 256;
                }
                if (new_mss < peer_mss_) {
                    if (0 == orig_peer_mss_) {
                        orig_peer_mss_ = peer_mss_;
                    }
                    peer_mss_ = static_cast<UInt16>(new_mss);
                    cc_.mss = peer_mss_;
                    ResplitRetransQueue(static_cast<UInt16>(new_mss));
                    mtu_probe_deadline_ = MtuNowUs() + mtu_probe_interval_;
                    timers_dirty_.store(true, std::memory_order_relaxed);
                }
            }
            void SetMtuProbeInterval(UInt32 us) noexcept { mtu_probe_interval_ = (0 == us) ? 1 : us; }
            static UInt64 MtuNowUs() noexcept {
                return static_cast<UInt64>(
                    std::chrono::duration_cast<std::chrono::microseconds>(
                        std::chrono::steady_clock::now().time_since_epoch()).count());
            }

            void SetSndBuf(UInt32 bytes) noexcept { snd_buf_ = (0 == bytes) ? kMinSndBuf : bytes; }
            UInt32 SndBuf() const noexcept { return snd_buf_; }
            UInt32 SndInflight() const noexcept {
                std::lock_guard<std::recursive_mutex> scope(syncobj_);
                return snd_nxt_ - snd_una_;
            }
            UInt32 Cwnd() const noexcept {
                std::lock_guard<std::recursive_mutex> scope(syncobj_);
                return cc_.snd_cwnd;
            }
            UInt32 SrttUs() const noexcept {
                std::lock_guard<std::recursive_mutex> scope(syncobj_);
                return srtt_;
            }
            UInt32 Ssthresh() const noexcept {
                std::lock_guard<std::recursive_mutex> scope(syncobj_);
                return cc_.snd_ssthresh;
            }
            UInt32 SndWnd() const noexcept {
                std::lock_guard<std::recursive_mutex> scope(syncobj_);
                return snd_wnd_;
            }
            UInt32 RetransmitCount() const noexcept {
                std::lock_guard<std::recursive_mutex> scope(syncobj_);
                return retransmit_count_;
            }
            UInt32 TotalRetransPkts() const noexcept {
                std::lock_guard<std::recursive_mutex> scope(syncobj_);
                return total_retrans_pkts_;
            }
            UInt32 AppLimitedMarker() const noexcept {
                std::lock_guard<std::recursive_mutex> scope(syncobj_);
                return cc_.app_limited;
            }
            UInt64 DeliveredPkts() const noexcept {
                std::lock_guard<std::recursive_mutex> scope(syncobj_);
                return cc_.delivered_pkts;
            }
            UInt32 LostOutPkts() const noexcept {
                std::lock_guard<std::recursive_mutex> scope(syncobj_);
                return lost_out_pkts_;
            }
            UInt32 RetransOutPkts() const noexcept {
                std::lock_guard<std::recursive_mutex> scope(syncobj_);
                return retrans_out_pkts_;
            }
            UInt32 DsackDups() const noexcept {
                std::lock_guard<std::recursive_mutex> scope(syncobj_);
                return dsack_dups_;
            }
            void SetTwoMsl(UInt32 us) noexcept { two_msl_us_ = (0 == us) ? 1 : us; }
            bool TimersDirty() const noexcept {
                return timers_dirty_.load(std::memory_order_relaxed);
            }
            UInt64 TimeWaitDeadline() const noexcept {
                std::lock_guard<std::recursive_mutex> scope(syncobj_);
                return timewait_deadline_;
            }
            void SetQuickAck(bool on) noexcept { quickack_ = on; }
            void SetSackOk(bool on) noexcept { sack_ok_ = on; }
            void SetPeerTimestampsOffered(bool on) noexcept { peer_ts_offered_ = on; }
            void SetTsoTx(bool on) noexcept { tso_tx_ = on; }
            bool TsoTx() const noexcept { return tso_tx_; }
            UInt32 RetransQueueSize() const noexcept {
                return static_cast<UInt32>(retrans_queue_.size());
            }
            UInt32 PipeInFlightBytesPublic() const noexcept {
                return PipeInFlightBytes();
            }
            UInt32 PipeWalkReference() const noexcept {
                UInt32 sacked = 0;
                UInt32 lost = 0;
                UInt32 retrans = 0;
                for (const SentSeg& seg : retrans_queue_) {
                    sacked += seg.sacked;
                    if (0 != seg.lost && seg.sacked < seg.len) {
                        lost += seg.len - seg.sacked;
                    }
                    if (0 != seg.is_retrans) {
                        retrans += seg.len - seg.sacked;
                    }
                }
                const UInt32 inflight = snd_nxt_ - snd_una_;
                const UInt32 left_out = sacked + lost;
                const UInt32 base = (inflight > left_out) ? (inflight - left_out) : 0;
                return base + retrans;
            }
            bool QuickAck() const noexcept {
                std::lock_guard<std::recursive_mutex> scope(syncobj_);
                return quickack_;
            }
            void SetFinWait2Timeout(UInt32 us) noexcept { finwait2_timeout_ = (0 == us) ? 1 : us; }
            UInt64 FinWait2Deadline() const noexcept {
                std::lock_guard<std::recursive_mutex> scope(syncobj_);
                return finwait2_deadline_;
            }
            void SetSynRetries(UInt32 n) noexcept { syn_retries_ = n; }
            UInt32 SynRetries() const noexcept {
                std::lock_guard<std::recursive_mutex> scope(syncobj_);
                return syn_retries_;
            }
            void SetTfoCookie(const Byte* cookie) noexcept {
                if (NULLPTR != cookie) {
                    std::memcpy(tfo_cookie_, cookie, 8);
                    has_tfo_cookie_ = true;
                    if (tfo_cb_) {
                        tfo_cb_(cookie);
                    }
                } else {
                    has_tfo_cookie_ = false;
                }
            }
            void SetTfoCookieCallback(std::function<void(const Byte*)> cb) noexcept {
                tfo_cb_ = std::move(cb);
            }
            bool HasTfoCookie() const noexcept { return has_tfo_cookie_; }
            const Byte* TfoCookie() const noexcept { return has_tfo_cookie_ ? tfo_cookie_ : NULLPTR; }
            bool VerifyTfoCookie(const Byte* cookie) const noexcept {
                if (NULLPTR == cookie) {
                    return false;
                }
                UInt32 bound[4];
                TfoBoundAddr(bound);
                return tfo_.Check(bound, cookie);
            }
            void SetRto(UInt32 us) noexcept {
                rto_ = (0 == us) ? 1 : us;
                if (rto_ > 60ull * 1000000u) {
                    rto_ = 60 * 1000000u;
                }
            }
            void EnterTimeWait(TimePoint now) noexcept {
                timewait_deadline_ = now + two_msl_us_;





                timers_dirty_.store(true, std::memory_order_relaxed);
            }
            void SetKeepalive(UInt64 idle_us, UInt64 intvl_us, UInt32 cnt) noexcept {
                keepalive_idle_ = idle_us;
                keepalive_intvl_ = (0 == intvl_us) ? 1000000 : intvl_us;
                keepalive_cnt_ = (0 == cnt) ? 8 : cnt;
                if (0 < keepalive_idle_) {
                    timers_dirty_.store(true, std::memory_order_relaxed);
                }
            }
            void SetUserTimeout(UInt64 timeout_us) noexcept {
                user_timeout_us_ = timeout_us;
                if (0 < user_timeout_us_) {
                    timers_dirty_.store(true, std::memory_order_relaxed);
                }
            }
            UInt64 UserTimeout() const noexcept { return user_timeout_us_; }
            UInt64 PersistDeadline() const noexcept {
                std::lock_guard<std::recursive_mutex> scope(syncobj_);
                return persist_deadline_;
            }
            void SetPersistInterval(UInt32 us) noexcept {
                persist_interval_ = (0 == us) ? 1 : us;
                persist_base_ = persist_interval_;
            }
            void OnPersistTimer(TimePoint now) noexcept;
            UInt64 PacingRate() const noexcept {
                std::lock_guard<std::recursive_mutex> scope(syncobj_);
                return cc_.pacing_rate;
            }
            UInt64 KeepaliveIdle() const noexcept {
                std::lock_guard<std::recursive_mutex> scope(syncobj_);
                return keepalive_idle_;
            }
            UInt64 KeepaliveInterval() const noexcept {
                std::lock_guard<std::recursive_mutex> scope(syncobj_);
                return keepalive_intvl_;
            }
            UInt32 KeepaliveCount() const noexcept {
                std::lock_guard<std::recursive_mutex> scope(syncobj_);
                return keepalive_cnt_;
            }
            UInt32 DupAcks() const noexcept {
                std::lock_guard<std::recursive_mutex> scope(syncobj_);
                return dup_acks_;
            }
            bool FastRecovery() const noexcept {
                std::lock_guard<std::recursive_mutex> scope(syncobj_);
                return fast_recovery_;
            }
            UInt32 HighSeq() const noexcept {
                std::lock_guard<std::recursive_mutex> scope(syncobj_);
                return high_seq_;
            }
            Int32 UndoRetrans() const noexcept {
                std::lock_guard<std::recursive_mutex> scope(syncobj_);
                return undo_retrans_;
            }
            bool RtoPending() const noexcept {
                std::lock_guard<std::recursive_mutex> scope(syncobj_);
                return rto_pending_;
            }
            UInt32 FrontSeq() const noexcept {
                std::lock_guard<std::recursive_mutex> scope(syncobj_);
                return retrans_queue_.empty() ? 0 : retrans_queue_.front().seq;
            }
            void OnRetransmitTimer(TimePoint now) noexcept;
            UInt32 Rto() const noexcept { return rto_; }

            TcpState State() const noexcept { return state_; }
            UInt32 SndNxt() const noexcept { return snd_nxt_; }
            UInt32 SndUna() const noexcept { return snd_una_; }
            UInt32 RcvNxt() const noexcept { return rcv_nxt_; }
            UInt32 Window() const noexcept { return window_; }
            UInt32 InflightBytes() const noexcept { return snd_nxt_ - snd_una_; }
            struct SentSeg {
                UInt32      seq = 0;
                UInt32      len = 0;
                TimePoint   sent_at = 0;
                UInt32      rto = 0;
                UInt32      retries = 0;
                UInt32      sacked = 0;
                UInt64      sent_delivered = 0;
                Byte        app_limited = 0;
                Byte        is_retrans = 0;
                UInt32      pkt_count = 1;
                UInt64      sent_delivered_pkts = 0;
                Byte        lost = 0;
                Byte        retrans_out_retired = 0;
                buf::BufRef data;
            };

            struct ConnCheckpoint {
                TcpState state      = TcpState::kClosed;
                UInt32   snd_una    = 0;
                UInt32   snd_nxt    = 0;
                UInt32   rcv_nxt    = 0;
                UInt32   snd_wnd    = 65535;
                UInt32   window     = 65535;
                UInt32   rcv_wnd    = 65535;
                Byte     rcv_wscale = 0;
                Byte     snd_wscale = 0;
                UInt32   rto        = 1000000;
                UInt32   srtt       = 0;
                UInt32   rttvar     = 0;
                std::vector<Byte>              pending_send;
                std::deque<SentSeg>            retrans_queue;
            };
            ConnCheckpoint MakeCheckpoint() const noexcept;
            void ApplyCheckpoint(const ConnCheckpoint& ckpt) noexcept;
            void SetRecvHandler(RecvCallback cb) noexcept { recv_cb_ = std::move(cb); }
            void SetUrgentCallback(std::function<void()> cb) noexcept {
                urgent_cb_ = std::move(cb);
            }
            void SetStateChangeCallback(StateChangeCallback cb) noexcept { state_change_cb_ = std::move(cb); }
            void SetNodelay(bool enabled) noexcept { nodelay_ = enabled; }
            bool Nodelay() const noexcept { return nodelay_; }
            void SetEcnRequested(bool enabled) noexcept { ecn_requested_ = enabled; }
            bool EcnRequested() const noexcept { return ecn_requested_; }
            void SetNoSackPermitted(bool disabled) noexcept { no_sack_permitted_ = disabled; }
            bool NoSackPermitted() const noexcept { return no_sack_permitted_; }
            bool EcnActive() const noexcept { return ecn_active_; }
            void SetCeSeen() noexcept { ecn_ce_seen_ = true; }
            UInt16 AckFlags() const noexcept {
                return static_cast<UInt16>(kFlagAck |
                                           ((ecn_active_ && ecn_ce_seen_) ? kFlagEce : 0));
            }
            UInt16 AdvertisedWindow() const noexcept {
                if (rcv_blocked_ || ooo_bytes_ >= window_) {
                    return 0;
                }
                return static_cast<UInt16>((window_ - ooo_bytes_) >> rcv_wscale_);
            }
            void SetRcvBuf(UInt32 bytes) noexcept {
                constexpr UInt32 kMaxRcvBuf = 65535u << 7;
                const UInt32 v = (bytes < 1) ? 1u : ((bytes > kMaxRcvBuf) ? kMaxRcvBuf : bytes);
                window_ = v;
                rcv_wnd_ = v;
                cc_.rcv_wnd = v;
            }
            void SetRcvWscale(Byte factor) noexcept { rcv_wscale_ = (14 < factor) ? 14 : factor; }
            Byte SndWscale() const noexcept { return snd_wscale_; }
            void SetSndWscale(Byte factor) noexcept { snd_wscale_ = (14 < factor) ? 14 : factor; }

        private:
            void Transition(TcpState next) noexcept;
            void SendSegment(UInt32 seq, UInt32 ack, UInt16 flags, const Byte* payload, UInt32 payload_len) noexcept;
            Byte BuildSackRanges(UInt32* out, Byte max_pairs) const noexcept;
            void SendChallengeAck() noexcept;
            void SendDupAck() noexcept;
            void UpdateRto(UInt32 sample_us) noexcept;
            void ArmRetransmit(TimePoint now, UInt32 interval_us = 0) noexcept;
            void RetransmitFront(TimePoint now, bool fresh_ts = false) noexcept;
            void ResplitRetransQueue(UInt16 new_mss) noexcept;
            void OnAckReceived(UInt32 ack, bool ece, TimePoint now, const TcpOpts* opts) noexcept;
            void RackDetectLoss(TimePoint now) noexcept;
            UInt32 PipeBytes() const noexcept;
            UInt32 PipeInFlightBytes() const noexcept;
            void PipeAccountSeg(const SentSeg& seg, int sign) noexcept;
            void PipeAccountFields(UInt32 len, UInt32 sacked, Byte lost,
                                   Byte is_retrans, int sign) noexcept;
            void PipeReaccountSeg(const SentSeg& seg, UInt32 old_sacked,
                                  Byte old_lost, Byte old_is_retrans) noexcept;
            UInt32 PacingEdtUs(TimePoint now) const noexcept;
            void EmitRateSample(TimePoint now, UInt32 acked, UInt32 rtt_sample,
                                UInt64 prior_in_flight_bytes, UInt32 ack) noexcept;
            void RetransmitEarliestMissing(TimePoint now, const TcpOpts* opts) noexcept;
            bool ProcessClosingData(const Byte* payload, UInt32 payload_len, UInt32 seq,
                                    bool has_fin, TimePoint now, UInt32 ts_val = 0) noexcept;
            void CutCwnd() noexcept;
            void EndCwndReduction() noexcept;
            void SetCaState(Byte new_state) noexcept;
            bool TcpMayUndo(const TcpOpts* opts) noexcept;
            void MaybeMarkAppLimited(UInt32 inflight, TimePoint now) noexcept;
            void MarkPoolLimited(UInt32 inflight) noexcept;
            void ClearAppLimitedMarker() noexcept;
            void NotifyTxStart(bool pipe_empty) noexcept;
            void NotifyStateChanged() noexcept;
            void MaybeFinishClose(TimePoint now) noexcept;
            static TimePoint NowUs() noexcept;
            void TfoBoundAddr(UInt32 out[4]) const noexcept {
                for (UInt32 i = 0; i < 4; ++i) {
                    out[i] = remote_.addr[i] ^ local_.addr[i];
                }
                out[0] ^= local_.port;
            }

            TcpState    state_;
            Endpoint    local_;
            Endpoint    remote_;
            UInt32      iss_      = 0;
            UInt32      irs_      = 0;
            UInt32      snd_una_  = 0;
            UInt32      snd_nxt_  = 0;
            UInt32      rcv_nxt_  = 0;
            UInt32      rcv_wnd_  = 65535;
            UInt32      snd_wnd_  = 65535;
            UInt32      snd_wl1_  = 0;
            UInt32      snd_wl2_  = 0;
            UInt32      window_   = 65535;
            UInt32      srtt_     = 0;
            UInt32      rttvar_   = 0;
            UInt32      rto_      = 1000000;
            UInt32      two_msl_us_ = 120 * 1000000;
            UInt64      timewait_deadline_ = 0;
            UInt32      persist_interval_ = 1000000;
            UInt32      persist_base_     = 1000000;
            UInt64      persist_deadline_ = 0;
            UInt64      keepalive_idle_ = 0;
            UInt64      keepalive_intvl_ = 75 * 1000000;
            UInt32      keepalive_cnt_ = 8;
            UInt32      keepalive_probes_ = 0;
            TimePoint   last_rx_ = 0;
            UInt16      orig_peer_mss_ = 0;
            UInt32      user_mss_ = 0;
            UInt32      mtu_probe_interval_ = 600 * 1000000;
            UInt64      mtu_probe_deadline_ = 0;
            std::atomic<bool> timers_dirty_{true};
            TimePoint   rto_deadline_ = 0;
            UInt32      dup_acks_ = 0;
            UInt32      fast_retransmit_seq_ = 0;
            bool        ack_pending_ = false;
            UInt32      ack_count_ = 0;
            TimePoint   ack_deadline_ = 0;
            TimePoint   challenge_deadline_ = 0;
            UInt32      challenge_count_ = 0;
            TimePoint   dupack_deadline_ = 0;
            UInt32      dupack_count_ = 0;
            struct OutSeg {
                std::vector<Byte> data;
                bool fin = false;
                UInt32 ts_val = 0;
            };
            bool TrimOooToFrontier() noexcept;
            std::map<UInt32, OutSeg> ooo_;
            UInt32      ooo_bytes_ = 0;
            std::deque<SentSeg> retrans_queue_;

            Byte        md5_key_[64];
            UInt32      md5_key_len_ = 0;
            UInt16      peer_mss_ = 1460;
            static constexpr UInt32 kMinSndBuf = 4096;
            static constexpr UInt32 kDefaultSndBuf = 65536;
            UInt32      snd_buf_ = kDefaultSndBuf;
            std::vector<Byte> pending_send_;
            mutable std::recursive_mutex syncobj_;
            TxSink      sink_;
            RecvCallback recv_cb_;
            std::function<void()> urgent_cb_;
            StateChangeCallback state_change_cb_;
            bool        close_pending_ = false;
            bool        nodelay_ = false;
            bool        quickack_ = false;
            Byte        tfo_cookie_[8] = { 0 };
            bool        has_tfo_cookie_ = false;
            std::vector<Byte> tfo_syn_data_;
            xtcp::core::TfoCookie tfo_;
            std::function<void(const Byte*)> tfo_cb_;
            UInt32      syn_retries_ = 6;
            UInt32      syn_retry_count_ = 0;
            UInt32      syn_rto_ = 0;
            UInt32      fin_rto_ = 0;
            UInt32      finwait2_timeout_ = 60 * 1000000;
            UInt64      finwait2_deadline_ = 0;
            bool        ecn_requested_ = false;
            bool        no_sack_permitted_ = false;
            bool        peer_syn_sack_ = false;
            bool        ecn_active_ = false;
            bool        ecn_ce_seen_ = false;
            bool        rcv_blocked_ = false;
            TimePoint   ecn_reduce_at_ = 0;
            UInt64      user_timeout_us_ = 0;
            bool        cwr_pending_ = false;
            Byte        rcv_wscale_ = 0;
            Byte        snd_wscale_ = 0;
            XtcpConnCc  cc_;
            std::unique_ptr<cc::XtcpCongestionOps> cc_ops_owner_;
            const cc::XtcpCongestionOps* cc_ops_ = NULLPTR;
            bool        fast_recovery_ = false;
            bool        ack_not_dup_ = false;
            UInt32      recover_fs_ = 0;

            UInt32      prr_delivered_ = 0;


            UInt32      prr_out_ = 0;

            bool        sack_ok_ = false;
            bool        timestamps_ok_ = false;
            bool        peer_ts_offered_ = false;
            bool        syn_ts_offered_ = false;
            bool        ts_enabled_ = true;
            UInt32      ts_recent_ = 0;
            UInt32      ts_recent_stamp_ = 0;
            bool        tso_tx_ = false;
            UInt32      retransmit_count_ = 0;
            UInt32      total_retrans_pkts_ = 0;
            UInt32      max_window_ = 0;
            UInt32      rack_losses_ = 0;
            UInt32      er_losses_ = 0;
            UInt32      dsack_undos_ = 0;
            UInt32      dsack_left_ = 0;
            UInt32      dsack_right_ = 0;
            bool        dsack_pending_ = false;
            UInt32      sack_retx_next_ = 0;
            UInt32      last_retx_seq_ = 0;
            UInt32      last_retx_len_ = 0;
            UInt32      dsack_retx_seq_ = 0;
            UInt32      dsack_retx_len_ = 0;
            UInt32      high_seq_ = 0;
            UInt32      prior_cwnd_ = 0;
            UInt32      prior_ssthresh_ = 0;
            bool        undo_marker_ = false;
            Int32       undo_retrans_ = -1;
            bool        episode_undone_ = true;
            UInt32      rto_ts_val_ = 0;

            bool        rto_pending_ = false;
            UInt32      icsk_retransmits_ = 0;
            UInt32      retrans_stamp_ts_ = 0;
            UInt32      rto_retx_end_ = 0;
            TimePoint   tlp_deadline_ = 0;
            bool        tlp_armed_ = false;
            TimePoint   first_outstanding_ = 0;
            UInt32      rack_seq_ = 0;
            TimePoint   rack_time_ = 0;
            UInt32      rack_reo_wnd_ = 0;
            TimePoint   pacing_deadline_ = 0;
            TimePoint   last_rate_sample_ = 0;
            UInt64      last_delivered_ = 0;
            UInt64      last_delivered_pkts_ = 0;
            UInt32      dsack_dups_ = 0;
            UInt64      batch_prior_delivered_ = 0;
            UInt64  batch_prior_delivered_pkts_ = 0;
            UInt32  lost_out_pkts_ = 0;
            UInt32  retrans_out_pkts_ = 0;
            UInt32  pipe_sacked_bytes_ = 0;
            UInt32  pipe_lost_bytes_ = 0;
            UInt32  pipe_retrans_bytes_ = 0;
            Byte        batch_app_limited_ = 0;
            bool        batch_retrans_ = false;
            bool        last_ack_delayed_ = false;
            buf::TxWaiter tx_waiter_;
        };

        class TcpListener {
        public:
            TcpListener(const Endpoint& local, UInt32 backlog, TxSink sink) noexcept;
            virtual ~TcpListener() noexcept;

            bool OnSyn(const Byte* data, UInt32 len, const Endpoint& remote) noexcept;
            void OnSynAck(const Byte* data, UInt32 len, const Endpoint& remote) noexcept;
            UInt32 Pending() const noexcept { return pending_; }
            void SetRcvBuf(UInt32 bytes) noexcept { rcv_buf_ = bytes; }

        private:
            struct SynEntry {
                Endpoint remote;
                UInt32   iss = 0;
                UInt64   created_us = 0;
            };

            Endpoint    local_;
            UInt32      backlog_ = 0;
            UInt32      pending_ = 0;
            UInt32      next_iss_ = 0;
            UInt32      rcv_buf_ = 0;
            SynEntry*   syn_queue_ = NULLPTR;
            TxSink      sink_;
        };
    }
}
#include <chrono>






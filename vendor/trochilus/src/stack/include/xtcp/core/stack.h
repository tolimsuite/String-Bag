#pragma once

#include <xtcp/stdafx.h>
#include <xtcp/buf/bufref.h>
#include <xtcp/ndi.h>
#include <xtcp/core/ip.h>
#include <xtcp/core/scheduler.h>
#include <xtcp/core/tcp.h>
#include <xtcp/mimt/mimt.h>
#include <xtcp/core/syncookies.h>
#include <xtcp/qdisc/qdisc.h>
#include <xtcp/options/options.h>
#include <deque>

#include <array>
#include <atomic>
#include <functional>
#include <memory>
#include <mutex>
#include <string>
#include <unordered_map>
#include <vector>

namespace xtcp {
    typedef std::function<void(UInt64 conn_id, const Byte* data, UInt32 len)> RecvHandler;
typedef std::function<bool(UInt64 conn_id, const Byte* data, UInt32 len)> RecvHandlerChecked;
    typedef std::function<void(UInt64 conn_id, core::TcpState state)> StateHandler;
    typedef std::function<bool(UInt64 conn_id, const core::Endpoint& remote,
                               const core::Endpoint& local)> AcceptHandler;
    typedef std::function<void(std::shared_ptr<mimt::MimtFlow> flow)> MimtOnFlow;

    inline UInt64 EndpointKey(const core::Endpoint& ep) noexcept {
        UInt64 h = (static_cast<UInt64>(ep.port) << 16) ^ ep.family;
        const UInt32 words = (6 == ep.family) ? 4 : 1;
        for (UInt32 i = 0; i < words; ++i) {
            h ^= static_cast<UInt64>(ep.addr[i]);
            h *= 0x9E3779B97F4A7C15ull;
            h ^= h >> 31;
        }
        return h;
    }

    class XtcpStack {
    public:
        static constexpr UInt32 kShardCount = 8;
        struct Shard;

        explicit XtcpStack(ndi::Backend* backend) noexcept;
        virtual ~XtcpStack() noexcept;
        bool Listen(const core::Endpoint& local) noexcept;
        bool StopListen(const core::Endpoint& local) noexcept;
        UInt64 Connect(const core::Endpoint& local, const core::Endpoint& remote) noexcept;
        UInt64 ConnectWithMd5(const core::Endpoint& local, const core::Endpoint& remote,
                              const Byte* key, UInt32 len) noexcept;
        UInt64 ConnectWithTfo(const core::Endpoint& local, const core::Endpoint& remote,
                              const Byte* data, UInt32 len) noexcept;
        bool Send(UInt64 conn_id, const Byte* data, UInt32 len) noexcept;
        bool TfoSendSynData(UInt64 conn_id, const Byte* data, UInt32 len) noexcept;
        void Close(UInt64 conn_id) noexcept;
        void Abort(UInt64 conn_id) noexcept;
        void OnPacket(buf::BufRef&& packet) noexcept;

         void SetRecvHandler(RecvHandler handler) noexcept {



             recv_handler_ = [h = std::move(handler)](UInt64 id, const Byte* d, UInt32 n) mutable {
                 if (h) {
                     h(id, d, n);
                 }
                 return true;
             };
         }
         void SetRecvHandlerChecked(RecvHandlerChecked handler) noexcept { recv_handler_ = std::move(handler); }
        void SetUrgentHandler(std::function<void(UInt64 conn_id)> handler) noexcept {
            urgent_handler_ = std::move(handler);
        }
        void SetStateHandler(StateHandler handler) noexcept { state_handler_ = std::move(handler); }
        void SetAcceptHandler(AcceptHandler handler) noexcept { accept_handler_ = std::move(handler); }
        void SetMd5Key(UInt64 conn_id, const Byte* key, UInt32 len) noexcept;
        void SetMd5KeyForListener(const core::Endpoint& local, const Byte* key, UInt32 len) noexcept;
        void StartMimt(MimtOnFlow on_flow) noexcept {
            std::lock_guard<std::mutex> scope(mimt_hook_mutex_);
            mimt_on_flow_ = std::move(on_flow);
        }
        UInt32 DispatchMimt() noexcept;
        UInt32 DispatchMimt(UInt32 shard_index) noexcept;
        static UInt32 ShardIndexOf(UInt64 conn_id) noexcept {
            return static_cast<UInt32>(conn_id >> 56) % kShardCount;
        }
        UInt32 PollAckTimers() noexcept;
        UInt32 PollAckTimers(UInt32 shard_index) noexcept;
        UInt32 ConnectionCount() const noexcept;
        UInt64 FragmentsReassembled() const noexcept;
        core::TcpState ConnectionState(UInt64 conn_id) const noexcept;
        Shard* ShardOfPacket(const ndi::Packet& p) noexcept;
        Shard* ShardOf(UInt64 conn_id) const noexcept;
        bool ConnectionExists(UInt64 conn_id) const noexcept;
        UInt64 ConnTimeWaitDeadline(UInt64 conn_id) const noexcept;
        void SetMaxConnections(UInt32 n) noexcept { max_conns_ = (0 == n) ? 1 : n; }
        void SetRcvBuf(UInt32 bytes) noexcept { rcv_buf_ = bytes; }
        void SetSndBuf(UInt32 bytes) noexcept { snd_buf_ = bytes; }
        void SetSyncookieThreshold(UInt32 n) noexcept { syncookie_threshold_ = n; }
        void SetTwoMsl(UInt32 us) noexcept { two_msl_us_ = (0 == us) ? 1 : us; }
        void SetTxQdisc(qdisc::XtcpQdisc* q) noexcept { tx_qdisc_ = q; }
        bool SetCongestionControl(UInt64 conn_id, const char* name) noexcept;
        UInt64 ConnPacingRate(UInt64 conn_id) const noexcept {
            Shard* shard = ShardOf(conn_id);
            std::lock_guard<std::recursive_mutex> scope(shard->syncobj_);
            auto it = shard->conns_.find(conn_id);
            if (it == shard->conns_.end() || NULLPTR == it->second->conn) {
                return 0;
            }
            return it->second->conn->PacingRate();
        }
        UInt16 ConnPeerMss(UInt64 conn_id) const noexcept {            Shard* shard = ShardOf(conn_id);            std::lock_guard<std::recursive_mutex> scope(shard->syncobj_);
            auto it = shard->conns_.find(conn_id);
            if (it == shard->conns_.end() || NULLPTR == it->second->conn) {
                return 0;
            }
            return it->second->conn->PeerMss();
        }
        UInt32 ConnOutstandingSegments(UInt64 conn_id) const noexcept {
            Shard* shard = ShardOf(conn_id);
            std::lock_guard<std::recursive_mutex> scope(shard->syncobj_);
            auto it = shard->conns_.find(conn_id);
            if (it == shard->conns_.end() || NULLPTR == it->second->conn) {
                return 0;
            }
            return it->second->conn->RetransQueueSize();
        }
        UInt32 ConnRetransmitCount(UInt64 conn_id) const noexcept {
            Shard* shard = ShardOf(conn_id);
            std::lock_guard<std::recursive_mutex> scope(shard->syncobj_);
            auto it = shard->conns_.find(conn_id);
            if (it == shard->conns_.end() || NULLPTR == it->second->conn) {
                return 0;
            }
            return it->second->conn->RetransmitCount();
        }
        struct ConnInfo {
            UInt32 cwnd = 0;
            UInt32 ssthresh = 0;
            UInt32 snd_wnd = 0;
            UInt32 rtt_us = 0;
            UInt64 pacing_bps = 0;
            UInt32 rto_us = 0;
            UInt32 inflight = 0;
        };
        bool ConnGetInfo(UInt64 conn_id, ConnInfo& out) const noexcept {
            Shard* shard = ShardOf(conn_id);
            std::lock_guard<std::recursive_mutex> scope(shard->syncobj_);
            auto it = shard->conns_.find(conn_id);
            if (it == shard->conns_.end() || NULLPTR == it->second->conn) {
                return false;
            }
            out.cwnd = it->second->conn->Cwnd();
            out.ssthresh = it->second->conn->Ssthresh();
            out.snd_wnd = it->second->conn->SndWnd();
            out.rtt_us = it->second->conn->SrttUs();
            out.pacing_bps = it->second->conn->PacingRate();
            out.rto_us = it->second->conn->Rto();
            out.inflight = it->second->conn->InflightBytes();
            return true;
        }
        void SetDefaultCongestionControl(const char* name) noexcept;
        const char* DefaultCongestionControl() const noexcept { return default_cc_.c_str(); }
        void SetDefaultEcn(bool on) noexcept { default_ecn_ = on; }
        void SetDefaultNoSack(bool on) noexcept { default_no_sack_ = on; }
        void ConnStats(UInt64 conn_id, UInt32& inflight, UInt32& cwnd,
                       UInt32& ssthresh, UInt32& snd_wnd, UInt32& retx,
                       UInt64& rto_deadline, UInt32& dup_acks, UInt32& fast_rec,
                       UInt32& front_seq, UInt32& snd_una, UInt16& local_port,
                       UInt16& remote_port) const noexcept;
        bool GetLocalEndpoint(UInt64 conn_id, core::Endpoint& out) const noexcept;
        bool GetRemoteEndpoint(UInt64 conn_id, core::Endpoint& out) const noexcept;
        UInt64 TxCount() const noexcept {
            UInt64 total = 0;
            for (UInt32 i = 0; i < kShardCount; ++i) {
                total += tx_count_[i].load(std::memory_order_relaxed);
            }
            return total;
        }
        bool SetOption(UInt64 conn_id, options::SocketOption opt,
                       const void* value, UInt32 len) noexcept;
        bool GetOption(UInt64 conn_id, options::SocketOption opt,
                       void* out, UInt32& len) const noexcept;
        void SetKeepalive(UInt64 conn_id, UInt64 idle_us, UInt64 intvl_us, UInt32 cnt) noexcept;
        void SetUserTimeout(UInt64 conn_id, UInt64 timeout_us) noexcept;
        void SetFinWait2Timeout(UInt64 conn_id, UInt32 us) noexcept;
        void SetMtuProbeInterval(UInt64 conn_id, UInt32 us) noexcept;
        void SetPersistInterval(UInt64 conn_id, UInt32 us) noexcept;
        void SetTfoCookieFor(const core::Endpoint& remote, const Byte* cookie) noexcept;
        bool GetTfoCookieFor(const core::Endpoint& remote, Byte out[8]) const noexcept;

    private:
        struct ConnEntry {
            UInt64              id = 0;
            core::Endpoint      local;
            core::Endpoint      remote;
            core::FlowKey       key;
            core::TcpConn*      conn = NULLPTR;









            UInt64              qdisc_rate_cached = 0;
            const qdisc::XtcpQdisc* qdisc_cached = NULLPTR;
        };

        struct ConnSlab {
            static constexpr UInt32 kChunkSlots = 64;
            struct Chunk {
                alignas(core::TcpConn) Byte conns[kChunkSlots * sizeof(core::TcpConn)];
                alignas(ConnEntry)     Byte entries[kChunkSlots * sizeof(ConnEntry)];
            };
            std::vector<std::unique_ptr<Chunk>> chunks_;
            std::vector<UInt32>                 free_slots_;
            UInt32                              next_slot_ = 0;

            UInt32 TotalSlots() const noexcept { return static_cast<UInt32>(chunks_.size()) * kChunkSlots; }
            core::TcpConn* ConnAt(UInt32 idx) const noexcept {
                return reinterpret_cast<core::TcpConn*>(
                    chunks_[idx / kChunkSlots]->conns + (idx % kChunkSlots) * sizeof(core::TcpConn));
            }
            ConnEntry* EntryAt(UInt32 idx) const noexcept {
                return reinterpret_cast<ConnEntry*>(
                    chunks_[idx / kChunkSlots]->entries + (idx % kChunkSlots) * sizeof(ConnEntry));
            }
            bool AllocSlot(ConnEntry*& entry, core::TcpConn*& conn) noexcept {
                entry = NULLPTR;
                conn = NULLPTR;
                UInt32 idx = 0;
                if (!free_slots_.empty()) {
                    idx = free_slots_.back();
                    free_slots_.pop_back();
                } else if (next_slot_ < TotalSlots()) {
                    idx = next_slot_++;
                } else {
                    auto chunk = std::make_unique<Chunk>();
                    if (NULLPTR == chunk.get()) {
                        return false;
                    }
                    chunks_.push_back(std::move(chunk));
                    idx = next_slot_++;
                }
                entry = EntryAt(idx);
                conn = ConnAt(idx);
                new (entry) ConnEntry();
                return true;
            }
            void FreeSlot(ConnEntry* e) noexcept {
                if (NULLPTR == e) {
                    return;
                }
                if (NULLPTR != e->conn) {
                    e->conn->~TcpConn();
                    e->conn = NULLPTR;
                }




                const Byte* eb = reinterpret_cast<const Byte*>(e);
                UInt32 idx = 0;
                bool found = false;
                for (UInt32 c = 0; c < chunks_.size() && !found; ++c) {
                    const Byte* base = chunks_[c]->entries;
                    const Byte* end = base + kChunkSlots * sizeof(ConnEntry);
                    if (eb >= base && eb < end) {
                        idx = c * kChunkSlots + static_cast<UInt32>((eb - base) / sizeof(ConnEntry));
                        found = true;
                    }
                }
                e->~ConnEntry();
                if (found) {
                    free_slots_.push_back(idx);
                }
            }
        };

    public:
        struct Shard {
            std::recursive_mutex                              syncobj_;
            ConnSlab                                        slab_;
            std::unordered_map<UInt64, ConnEntry*>             conns_;















            struct TxRetry {
                buf::BufRef ref;
                UInt16      eth_type = 0;
                TxRetry*    next = nullptr;
            };





            static constexpr UInt32 kTxRetryCap = 65536;
            std::atomic<UInt32>                                tx_retry_count_{0};
            std::atomic<TxRetry*>                             tx_retry_head_{nullptr};














            struct FlowSlot {
                UInt64         h = 0;
                core::FlowKey  key;
                ConnEntry*     entry = NULLPTR;
            };
            std::vector<FlowSlot> flow_slots_;
            UInt32              flow_mask_ = 0;
            UInt32              flow_live_ = 0;
            UInt32              flow_used_ = 0;

            static UInt64 FlowHashOf(const core::FlowKey& key) noexcept {







                UInt64 h = core::scheduler_hash::HashFlowKey(key);
                h ^= h >> 33;
                h *= 0xFF51AFD7ED558CCDull;
                h ^= h >> 33;
                h *= 0xC4CEB9FE1A85EC53ull;
                h ^= h >> 33;
                return h | (1ull << 32);
            }
            void FlowInit(UInt32 capacity) noexcept {
                flow_mask_ = capacity - 1;
                flow_slots_.resize(capacity);
            }
            ConnEntry* FlowFind(UInt64 h, const core::FlowKey& key) noexcept {
                if (0 == flow_mask_) {
                    return NULLPTR;
                }
                UInt32 idx = static_cast<UInt32>(h) & flow_mask_;
                for (UInt32 i = 0; i <= flow_mask_; ++i) {
                    const FlowSlot& s = flow_slots_[idx];
                    if (0 == s.h) {
                        return NULLPTR;
                    }
                    if (s.h == h && s.key == key) {
                        return s.entry;
                    }
                    idx = (idx + 1) & flow_mask_;
                }
                return NULLPTR;
            }
            void FlowInsert(UInt64 h, const core::FlowKey& key, ConnEntry* e) noexcept {
                if (0 == flow_mask_ || flow_used_ * 2 >= flow_mask_ + 1) {
                    FlowGrow();
                }
                UInt32 idx = static_cast<UInt32>(h) & flow_mask_;
                for (UInt32 i = 0; i <= flow_mask_; ++i) {
                    FlowSlot& s = flow_slots_[idx];
                    if (0 == s.h || (s.h == h && s.key == key)) {
                    if (0 == s.h) {
                        ++flow_used_;
                    }
                    s.h = h;
                    s.key = key;
                    if (NULLPTR == s.entry) {
                        ++flow_live_;
                    }
                    s.entry = e;
                    return;
                    }
                    idx = (idx + 1) & flow_mask_;
                }

                FlowGrow();
                FlowInsert(h, key, e);
            }
            void FlowErase(UInt64 h, const core::FlowKey& key) noexcept {
                if (0 == flow_mask_) {
                    return;
                }
                UInt32 idx = static_cast<UInt32>(h) & flow_mask_;
                for (UInt32 i = 0; i <= flow_mask_; ++i) {
                    FlowSlot& s = flow_slots_[idx];
                    if (0 == s.h) {
                        return;
                    }
                    if (s.h == h && s.key == key) {
                        s.entry = NULLPTR;
                        --flow_live_;
                        return;
                    }
                    idx = (idx + 1) & flow_mask_;
                }
            }
            void FlowGrow() noexcept {
                const UInt32 old_cap = (0 == flow_mask_) ? 0 : flow_mask_ + 1;
                const UInt32 new_cap = (0 == old_cap) ? 256 : old_cap * 2;
                std::vector<FlowSlot> old = std::move(flow_slots_);
                flow_mask_ = new_cap - 1;
                flow_slots_.resize(new_cap);
                flow_live_ = 0;
                flow_used_ = 0;
                for (const FlowSlot& s : old) {
                    if (NULLPTR != s.entry) {


                        UInt32 idx = static_cast<UInt32>(s.h) & flow_mask_;
                        for (UInt32 i = 0; i <= flow_mask_; ++i) {
                            FlowSlot& d = flow_slots_[idx];
                            if (0 == d.h) {
                                d = s;
                                ++flow_live_;
                                ++flow_used_;
                                break;
                            }
                            idx = (idx + 1) & flow_mask_;
                        }
                    }
                }
            }
            std::unordered_map<UInt64, std::shared_ptr<mimt::MimtFlow>> mimt_flows_;
            ~Shard() noexcept {


                for (auto& kv : conns_) {
                    slab_.FreeSlot(kv.second);
                }
            }
            std::atomic<UInt32>                             sweep_hint_{1};
        };

    private:
        void Emit(UInt64 conn_id, ConnEntry* conn, buf::BufRef&& packet) noexcept;
        void EmitLocked(UInt64 conn_id, ConnEntry* conn, buf::BufRef&& packet) noexcept;
        void SendOne(UInt64 conn_id, ConnEntry* conn, UInt16 eth_type, buf::BufRef&& packet) noexcept;
        void DrainTxQdisc(core::TimePoint now) noexcept;
        void EmitOrRetry(Shard& shard, ndi::Packet&& out) noexcept;
        void RetryBatch(Shard& shard, ndi::Packet* packets, UInt32 from, UInt32 count) noexcept;
        void RetryBatchSharded(ndi::Packet* packets, UInt32 from, UInt32 count) noexcept;
        static void MarkSweep(Shard& shard) noexcept {





            shard.sweep_hint_.fetch_or(1u, std::memory_order_relaxed);
        }
        core::FlowKey KeyOf(const core::Endpoint& local, const core::Endpoint& remote) const noexcept;
        bool IsListening(const core::Endpoint& local) const noexcept;
        static UInt32 DeriveIss(const core::Endpoint& local, const core::Endpoint& remote) noexcept;
        bool LookupListenerMd5Key(const core::Endpoint& dst, Byte* out_key, UInt32* out_len) const noexcept;
        void BindDataPath(UInt64 id, Shard& shard, const core::Endpoint& local,
                          const core::Endpoint& remote, core::TcpConn& conn,
                          bool as_accept) noexcept;
        Shard* ShardOf(const core::FlowKey& key) noexcept;

        std::recursive_mutex     backend_tx_mutex_;
        ndi::Backend*            backend_ = NULLPTR;
        ndi::BackendCaps         caps_ = ndi::kCapNone;
        std::vector<core::Endpoint> listeners_;
        std::unordered_map<UInt64, std::array<Byte, 64>> listener_md5_;
        std::unordered_map<UInt64, UInt32> listener_md5_len_;
        std::unique_ptr<Shard[]> shards_;
        RecvHandlerChecked      recv_handler_;
        std::function<void(UInt64)> urgent_handler_;
        StateHandler             state_handler_;
        AcceptHandler            accept_handler_;
        MimtOnFlow               mimt_on_flow_;
        mutable std::mutex       mimt_hook_mutex_;
        mutable std::recursive_mutex syncobj_;
        core::IpFragTable            ipfrag_;
        std::atomic<UInt64>      next_id_{0};
        std::atomic<UInt32>      conn_count_{0};
        UInt32                   max_conns_ = 16384;
        std::string              default_cc_ = "kcc";
        bool                     default_ecn_ = false;
        bool                     default_no_sack_ = false;
        core::Syncookies         syncookies_;
        UInt32                   syncookie_threshold_ = 0;
        UInt32                   two_msl_us_ = 120 * 1000000;
        UInt32                   rcv_buf_ = 0;
        UInt32                   snd_buf_ = 0;
        std::atomic<UInt16>      next_ephemeral_{49152};
        qdisc::XtcpQdisc*        tx_qdisc_ = NULLPTR;
        std::atomic<core::TimePoint> qdisc_next_pacing_{0};
        std::atomic<UInt32>          closed_rst_count_ = 0;
        std::atomic<core::TimePoint> closed_rst_window_ = 0;
        mutable std::recursive_mutex tfo_sync_;



    static constexpr UInt32 kTfoCookieCacheMax = 64;
    mutable std::unordered_map<UInt64, std::pair<std::array<Byte, 8>, UInt64>> tfo_cookies_;
        std::atomic<UInt64>      tx_count_[kShardCount];
    };
}



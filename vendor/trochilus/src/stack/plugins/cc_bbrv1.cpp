#include <xtcp/cc/cc.h>

#include <new>

namespace {
    using namespace xtcp;
    using namespace xtcp::cc;

    constexpr UInt32 kUnit = 1000000;
    constexpr UInt32 kCycleLen = 8;
    constexpr UInt32 kBwWindow = 10;
    constexpr UInt32 kMinRttWinSec = 10;
    constexpr UInt32 kCwndMinTarget = 4;
    constexpr UInt32 kHighGain = kUnit * 2885 / 1000 + 1;
    constexpr UInt32 kCwndGain = kUnit * 2;
    constexpr UInt32 kFullBwThresh = kUnit * 5 / 4;

    constexpr UInt32 kPacingGain[kCycleLen] = {
        kUnit * 5 / 4, kUnit * 3 / 4,
        kUnit, kUnit, kUnit, kUnit, kUnit, kUnit,
    };

    enum class BbrMode : Byte {
        kStartup = 0,
        kDrain = 1,
        kProbeBw = 2,
        kProbeRtt = 3,
    };

    struct BbrState {
        UInt32  min_rtt_us = 0;
        UInt32  min_rtt_stamp = 0;
        UInt32  now_us = 0;
        UInt32  probe_rtt_enter = 0;
        UInt32  saved_pacing_gain = 0;
        Byte    saved_cycle_idx = 0;
        UInt32  bw_window[kBwWindow] = { 0 };
        UInt32  bw_next = 0;
        UInt32  bw_count = 0;
        UInt32  full_bw = 0;
        UInt32  full_bw_cnt = 0;
        UInt32  pacing_gain = kHighGain;
        UInt32  cwnd_gain = kHighGain;
        UInt32  prior_cwnd = 0;
        Byte    mode = static_cast<Byte>(BbrMode::kStartup);
        Byte    full_bw_reached = 0;
        Byte    cycle_idx = 0;

        UInt32 MaxBw() const noexcept {
            UInt32 best = 0;
            for (UInt32 i = 0; i < bw_count; ++i) {
                if (bw_window[i] > best) {
                    best = bw_window[i];
                }
            }
            return best;
        }
        void AddBw(UInt32 bw) noexcept {
            bw_window[bw_next] = bw;
            bw_next = (bw_next + 1) % kBwWindow;
            if (bw_count < kBwWindow) {
                ++bw_count;
            }
        }
    };

    BbrState* Priv(XtcpConnCc* sk) noexcept {
        if (NULLPTR == sk) {
            return NULLPTR;
        }
        if (NULLPTR == sk->ca_priv) {
            sk->ca_priv = new (std::nothrow) BbrState();
        }
        return static_cast<BbrState*>(sk->ca_priv);
    }

    void BbrInit(XtcpConnCc* sk) noexcept {
        BbrState* b = Priv(sk);
        if (NULLPTR == b) {
            return;
        }
        b->mode = static_cast<Byte>(BbrMode::kStartup);
        b->pacing_gain = kHighGain;
        b->cwnd_gain = kHighGain;

        UInt64 rate = static_cast<UInt64>(sk->snd_cwnd) * sk->mss;
        if (0 != sk->rtt_min_us) {
            rate = rate * 1000000ull / sk->rtt_min_us;
        } else {
            rate = rate * 1000;
        }
        sk->pacing_rate = rate;
    }

    void BbrRelease(XtcpConnCc* sk) noexcept {
        if (NULLPTR != sk) {
            delete static_cast<BbrState*>(sk->ca_priv);
            sk->ca_priv = NULLPTR;
        }
    }

    UInt32 BbrSsthresh(XtcpConnCc* sk) noexcept {
        BbrState* b = Priv(sk);
        if (NULLPTR != b) {
            b->prior_cwnd = sk->snd_cwnd;
        }
        sk->snd_cwnd = kCwndMinTarget;
        return kCwndMinTarget;
    }

    void BbrSetState(XtcpConnCc* sk, Byte new_state) noexcept {
        (void)sk;
        (void)new_state;
    }

    void BbrCwndEvent(XtcpConnCc* sk, CaEvent ev) noexcept {
        BbrState* b = Priv(sk);
        if (NULLPTR == b) {
            return;
        }
        if (kCaEventLoss == ev) {




            sk->snd_cwnd = kCwndMinTarget;
        }
    }

    UInt32 BbrUndoCwnd(XtcpConnCc* sk) noexcept {
        BbrState* b = Priv(sk);
        if (NULLPTR != b && 0 != b->prior_cwnd) {
            sk->snd_cwnd = b->prior_cwnd;
        }
        return sk->snd_cwnd;
    }

    void BbrMain(XtcpConnCc* sk, const RateSample* rs) noexcept {
        BbrState* b = Priv(sk);
        if (NULLPTR == b) {
            return;
        }

        if (0 != rs->interval_us) {
            b->now_us += rs->interval_us;
            const UInt64 bw64 =
                (static_cast<UInt64>(rs->delivered) * kUnit) / rs->interval_us;
            const UInt32 bw = (bw64 > 0xFFFFFFFFu) ? 0xFFFFFFFFu : static_cast<UInt32>(bw64);
            b->AddBw(bw);









            if (bw >= (static_cast<UInt64>(b->full_bw) * kFullBwThresh / kUnit)) {
                b->full_bw_cnt = 0;
            } else {
                ++b->full_bw_cnt;
            }
            if (3 <= b->full_bw_cnt) {
                b->full_bw_reached = 1;
            }
            if (bw > b->full_bw) {
                b->full_bw = bw;
            }
        }

        if (0 != rs->rtt_us && (0 == b->min_rtt_us || rs->rtt_us < b->min_rtt_us)) {
            b->min_rtt_us = rs->rtt_us;
            b->min_rtt_stamp = b->now_us;
        }

        switch (static_cast<BbrMode>(b->mode)) {
        case BbrMode::kStartup:
            if (b->full_bw_reached) {




                b->mode = static_cast<Byte>(BbrMode::kDrain);
                b->pacing_gain = static_cast<UInt32>(kUnit * 1000ull / 2885);
                b->cwnd_gain = kHighGain;
            }
            break;
        case BbrMode::kDrain: {


            const UInt32 bw = b->MaxBw();
            const UInt64 bdp = (0 != b->min_rtt_us)
                ? static_cast<UInt64>(bw) * b->min_rtt_us / kUnit
                : 0;
            if (0 == bdp || static_cast<UInt64>(sk->inflight) <= bdp) {
                b->mode = static_cast<Byte>(BbrMode::kProbeBw);
                b->cycle_idx = 0;
                b->pacing_gain = kPacingGain[0];
                b->cwnd_gain = kCwndGain;
            }
            break;
        }
        case BbrMode::kProbeBw: {




            if (0 != b->min_rtt_stamp &&
                b->now_us - b->min_rtt_stamp >= kMinRttWinSec * 1000000ull) {
                b->saved_cycle_idx = b->cycle_idx;
                b->saved_pacing_gain = b->pacing_gain;
                b->probe_rtt_enter = b->now_us;
                b->mode = static_cast<Byte>(BbrMode::kProbeRtt);
            }





            const UInt32 bw = b->MaxBw();
            const UInt64 inflight = static_cast<UInt64>(sk->inflight);
            UInt64 target = inflight;
            if (0 != b->min_rtt_us && 0 != bw) {
                target = static_cast<UInt64>(bw) * b->min_rtt_us / kUnit;
                target = target * b->pacing_gain / kUnit;
            }
            bool advance = false;
            if (b->pacing_gain > kUnit) {
                advance = inflight >= target;
            } else if (b->pacing_gain < kUnit) {
                advance = inflight <= target;
            }
            if (advance) {
                b->cycle_idx = (b->cycle_idx + 1) % kCycleLen;
                b->pacing_gain = kPacingGain[b->cycle_idx];
            }
            break;
        }
        case BbrMode::kProbeRtt:




            b->pacing_gain = kUnit;
            if (b->now_us - b->probe_rtt_enter >= 200000) {
                b->cycle_idx = b->saved_cycle_idx;
                b->pacing_gain = b->saved_pacing_gain;
                b->mode = static_cast<Byte>(BbrMode::kProbeBw);
            }
            break;
        default:
            break;
        }

        const UInt32 bw = b->MaxBw();
        if (0 != bw) {






            UInt64 rate = static_cast<UInt64>(bw) * b->pacing_gain / kUnit;
            if (0 == rate) {
                rate = 1;
            }
            sk->pacing_rate = rate;
        }
            if (0 != b->min_rtt_us && 0 != bw) {
                UInt64 target = static_cast<UInt64>(bw) * b->min_rtt_us / kUnit;
                if (static_cast<Byte>(BbrMode::kProbeRtt) == b->mode) {



                    sk->snd_cwnd = kCwndMinTarget;
                } else {

                    target = target * b->cwnd_gain / kUnit;
                    if (0 != sk->mss) {
                        target = target / sk->mss + 1;
                    }



                    sk->snd_cwnd = (target > 0x7FFFFFFFull)
                        ? 0x7FFFFFFFu
                        : static_cast<UInt32>(target);
                }
            }
    }

    const XtcpCongestionOps& BbrOps() noexcept {
        static const XtcpCongestionOps ops = {
            "bbr",
            BbrInit,
            BbrRelease,
            BbrSsthresh,
            NULLPTR,
            BbrSetState,
            BbrCwndEvent,
            NULLPTR,
            BbrUndoCwnd,
            BbrMain,
            NULLPTR,
            0,
        };
        return ops;
    }
}

namespace xtcp {
    namespace cc {
        void RegisterBbrv1() noexcept {
            RegisterCongestionControl(BbrOps());
        }
    }
}

#include <xtcp/cc/cc.h>

#include <cmath>
#include <new>

namespace {
    using namespace xtcp;
    using namespace xtcp::cc;

    constexpr Double kCubicC = 0.4;
    constexpr Double kCubicBeta = 0.7;
    constexpr UInt32 kCubicCwndMin = 2;

    struct CubicState {
        UInt32  wmax = 0;
        Double  k = 0;
        UInt64  epoch_base = 0;
        UInt64  recovery_base = 0;
        UInt32  loss_cwnd = 0;
        Double  cnt = 0;
        UInt32  last_acked = 0;
        Byte    in_recovery = 0;
        Byte    initialized = 0;
    };

    CubicState* Priv(XtcpConnCc* sk) noexcept {
        if (NULLPTR == sk) {
            return NULLPTR;
        }
        if (NULLPTR == sk->ca_priv) {
            sk->ca_priv = new (std::nothrow) CubicState();
        }
        return static_cast<CubicState*>(sk->ca_priv);
    }

    void CubicInit(XtcpConnCc* sk) noexcept {
        CubicState* c = Priv(sk);
        if (NULLPTR != c) {
            c->epoch_base = sk->delivered;
            c->initialized = 1;
        }
    }

    void CubicRelease(XtcpConnCc* sk) noexcept {
        if (NULLPTR != sk) {
            delete static_cast<CubicState*>(sk->ca_priv);
            sk->ca_priv = NULLPTR;
        }
    }

    UInt32 CubicSsthresh(XtcpConnCc* sk) noexcept {
        CubicState* c = Priv(sk);
        if (NULLPTR != c) {




            c->wmax = sk->snd_cwnd;
            c->k = std::cbrt(static_cast<Double>(c->wmax) * (1.0 - kCubicBeta) / kCubicC);
            c->epoch_base = sk->delivered;
            c->cnt = 0;


            c->loss_cwnd = sk->snd_cwnd;
            c->recovery_base = sk->delivered;
            c->in_recovery = 1;
        }
        UInt32 ssthresh = static_cast<UInt32>(static_cast<Double>(sk->snd_cwnd) * kCubicBeta);
        if (ssthresh < kCubicCwndMin) {
            ssthresh = kCubicCwndMin;
        }
        return ssthresh;
    }

    void CubicCongAvoid(XtcpConnCc* sk, UInt32 ack, UInt32 acked) noexcept {
        (void)ack;
        CubicState* c = Priv(sk);
        if (NULLPTR == c) {
            return;
        }
        if (0 == sk->mss) {
            return;
        }



        if (sk->snd_cwnd < sk->snd_ssthresh) {
            sk->snd_cwnd += acked / sk->mss;
            if (0 == acked / sk->mss && 0 < acked) {
                ++sk->snd_cwnd;
            }


            if (sk->snd_cwnd > sk->snd_ssthresh) {
                sk->snd_cwnd = sk->snd_ssthresh;
            }
            return;
        }




        if (0 != c->in_recovery) {
            const UInt64 recov_bytes = static_cast<UInt64>(c->loss_cwnd) * sk->mss;
            if (sk->delivered - c->recovery_base >= recov_bytes) {
                c->in_recovery = 0;
            } else {
                return;
            }
        }



        if (1 > sk->snd_cwnd) {
            sk->snd_cwnd = 1;
        }
        const UInt64 round_bytes = (0 < c->wmax)
            ? static_cast<UInt64>(c->wmax) * sk->mss
            : static_cast<UInt64>(sk->snd_cwnd) * sk->mss;
        const Double t = (0 < round_bytes)
            ? static_cast<Double>(sk->delivered - c->epoch_base) / static_cast<Double>(round_bytes)
            : 0.0;
        const Double wmax_d = static_cast<Double>(c->wmax > sk->snd_cwnd ? c->wmax : sk->snd_cwnd);
        const Double dt = t - c->k;
        Double target = kCubicC * dt * dt * dt + wmax_d;
        if (target < static_cast<Double>(sk->snd_cwnd) + 1.0) {
            target = static_cast<Double>(sk->snd_cwnd) + 1.0;
        }



        const Double increment = (target - static_cast<Double>(sk->snd_cwnd)) /
                                 static_cast<Double>(sk->snd_cwnd);
        c->cnt += increment * (static_cast<Double>(acked) / static_cast<Double>(sk->mss));
        while (c->cnt >= 1.0) {
            c->cnt -= 1.0;
            if (sk->snd_cwnd < 0x7FFFFFFF) {
                ++sk->snd_cwnd;
            }
        }
        if (sk->snd_cwnd < kCubicCwndMin) {
            sk->snd_cwnd = kCubicCwndMin;
        }
    }

    UInt32 CubicUndoCwnd(XtcpConnCc* sk) noexcept {
        return sk->snd_cwnd;
    }

    void CubicCwndEvent(XtcpConnCc* sk, CaEvent ev) noexcept {
        (void)sk;
        if (kCaEventLoss == ev || kCaEventEcnCe == ev) {







        }
    }

    const XtcpCongestionOps& CubicOps() noexcept {
        static const XtcpCongestionOps ops = {
            "cubic",
            CubicInit,
            CubicRelease,
            CubicSsthresh,
            CubicCongAvoid,
            NULLPTR,
            CubicCwndEvent,
            NULLPTR,
            CubicUndoCwnd,
            NULLPTR,
            NULLPTR,
            0,
        };
        return ops;
    }
}

namespace xtcp {
    namespace cc {
        void RegisterCubic() noexcept {
            RegisterCongestionControl(CubicOps());
        }
    }
}

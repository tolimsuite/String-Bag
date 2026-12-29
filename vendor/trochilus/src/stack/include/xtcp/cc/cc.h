#pragma once

#include <xtcp/stdafx.h>
#include <xtcp/core/tcp.h>

namespace xtcp {
    namespace cc {
        using XtcpConnCc = core::XtcpConnCc;

        struct AckSample {
            UInt32  rtt_us     = 0;
            UInt32  acked      = 0;
            UInt32  delivered  = 0;
            UInt32  inflight   = 0;
        };

        struct RateSample {
            UInt32  delivered      = 0;
            UInt32  interval_us    = 0;
            UInt32  rtt_us         = 0;
            UInt32  lost           = 0;
            UInt32  lost_pkts      = 0;
            UInt32  acked          = 0;
            UInt32  is_app_limited = 0;
            UInt64  prior_delivered = 0;
            UInt64  delivered_total = 0;
            bool    is_ack_delayed = false;
            UInt32  delivered_pkts = 0;
            UInt64  prior_delivered_pkts = 0;
            UInt64  delivered_total_pkts = 0;
            UInt64  prior_in_flight_bytes = 0;
            UInt32  pacing_edt_us = 0;
        };

        inline bool IsLikelyDelayedAck(UInt32 acked, UInt32 popped, UInt32 newest_len,
                                       bool batch_retrans, bool prior_sacked,
                                       bool ece, bool sack_present,
                                       UInt64 sent_delivered, UInt64 delivered_after,
                                       UInt32 mss) noexcept {
            if (0 == acked || 0 == mss || acked >= mss) {
                return false;
            }
            if (1 != popped || acked != newest_len) {
                return false;
            }
            if (batch_retrans || prior_sacked || ece || sack_present) {
                return false;
            }
            return sent_delivered + acked == delivered_after;
        }

        inline bool IsAppLimited(UInt32 pending_bytes, bool tx_idle,
                                 UInt32 inflight_pkts, UInt32 cwnd_pkts,
                                 UInt32 lost_out_pkts, UInt32 retrans_out_pkts,
                                 UInt32 mss) noexcept {
            if (0 == mss) {
                return false;
            }
            return pending_bytes < mss && tx_idle &&
                   inflight_pkts < cwnd_pkts &&
                   lost_out_pkts <= retrans_out_pkts;
        }

        enum CaEvent : Byte {
            kCaEventLoss       = 0,
            kCaEventEcnCe      = 1,
            kCaEventAck        = 2,
            kCaEventDelayedAck = 3,
            kCaEventNewData    = 4,
            kCaEventTxStart    = 5,

            kCaEventCompleteCwr = 6,




        };

        struct XtcpCongestionOps {
            const char* name = NULLPTR;
            void (*init)(XtcpConnCc* sk) = NULLPTR;
            void (*release)(XtcpConnCc* sk) = NULLPTR;
            UInt32 (*ssthresh)(XtcpConnCc* sk) = NULLPTR;
            void (*cong_avoid)(XtcpConnCc* sk, UInt32 ack, UInt32 acked) = NULLPTR;
            void (*set_state)(XtcpConnCc* sk, Byte new_state) = NULLPTR;
            void (*cwnd_event)(XtcpConnCc* sk, CaEvent ev) = NULLPTR;
            void (*pkts_acked)(XtcpConnCc* sk, const AckSample* sample) = NULLPTR;
            UInt32 (*undo_cwnd)(XtcpConnCc* sk) = NULLPTR;
            void (*cong_control)(XtcpConnCc* sk, const RateSample* rs) = NULLPTR;
            UInt32 (*reinit_ssthresh)(XtcpConnCc* sk) = NULLPTR;
            Byte    flags = 0;
        };

        bool RegisterCongestionControl(const XtcpCongestionOps& ops) noexcept;
        bool UnregisterCongestionControl(const char* name) noexcept;
        const XtcpCongestionOps* FindCongestionControl(const char* name) noexcept;
        bool GetCongestionControl(const char* name, XtcpCongestionOps& out) noexcept;
        void ApplyRateSample(XtcpConnCc* sk, const XtcpCongestionOps* ops, const RateSample* rs,
                     UInt32 ack) noexcept;

        void RegisterBbrv1() noexcept;
        void RegisterCubic() noexcept;
        void RegisterKcc() noexcept;
        void RegisterBuiltinCc() noexcept;
    }
}

#pragma once

#include <xtcp/cc/cc.h>

namespace xtcp {
    namespace cc {
        struct KccSnapshot {
            UInt64 x_est = 0;
            UInt64 max_bw = 0;
            UInt64 full_bw = 0;
            UInt32 p_est = 0;
            UInt32 qdelay_avg = 0;
            UInt32 jitter_ewma = 0;
            UInt32 sample_cnt = 0;
            UInt32 min_rtt_us = 0;
            UInt32 rtt_cnt = 0;
            UInt32 confirm_cnt = 0;
            UInt32 confirm_slow_cnt = 0;
            UInt32 locked = 0;
            UInt32 locked_high_cnt = 0;
            UInt32 min_rtt_fast_fall_cnt = 0;
            UInt32 x_est_fall_cnt = 0;
            UInt32 srtt_guard_cnt = 0;
            UInt32 srtt_suppress_cnt = 0;
            UInt32 round_rtt_min = 0;
            UInt32 prev_round_rtt_min = 0;
            UInt32 mode = 0;
            UInt32 pacing_gain = 0;
            UInt32 cwnd_gain = 0;
            UInt32 cycle_idx = 0;
            UInt32 full_bw_reached = 0;
            UInt32 full_bw_cnt = 0;
            UInt32 has_seen_rtt = 0;

            UInt64 next_rtt_delivered = 0;
            UInt64 total_delivered = 0;
            UInt64 cycle_mstamp_us = 0;
            UInt64 last_ack_us = 0;
            UInt64 drain_enter_stamp_us = 0;
            UInt32 idle_restart = 0;
            UInt32 rand_state = 0;

            UInt32 ca_state = 0;
            UInt32 prev_ca_state = 0;
            UInt32 prior_cwnd = 0;
            UInt32 packet_conservation = 0;
        };

        bool KccGetSnapshot(const XtcpConnCc* sk, KccSnapshot* out) noexcept;

        void KccTestSetRandomSeed(UInt32 seed) noexcept;
        void KccTestSetRandomCounter(UInt32 counter) noexcept;
        void KccTestResetRandom() noexcept;
        UInt32 KccTestRandBelow(UInt32* state, UInt32 n) noexcept;
        UInt64 KccTestRandLimit(UInt32 n) noexcept;
        bool KccTestRandBelowFromRaw(UInt64 raw, UInt32 n, UInt32* out) noexcept;
        UInt32 KccTestIsNextCyclePhase(XtcpConnCc* sk, const RateSample* rs,
                                       UInt64 now_us) noexcept;
        UInt64 KccTestPacketsInNetAtEdt(UInt64 inflight_bytes, UInt32 gain, UInt32 mss,
                                        UInt64 bw_pkts, UInt32 edt_us,
                                        UInt32 tso_segs_goal) noexcept;
        UInt32 KccTestTsoSegsGoal(XtcpConnCc* sk) noexcept;
    }
}

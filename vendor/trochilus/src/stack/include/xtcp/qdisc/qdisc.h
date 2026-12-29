#pragma once

#include <xtcp/stdafx.h>
#include <xtcp/buf/bufref.h>
#include <xtcp/core/timer.h>

#include <chrono>
#include <mutex>

namespace xtcp {
    namespace qdisc {
        using xtcp::core::TimePoint;

        inline TimePoint NowUs() noexcept {
            return static_cast<TimePoint>(
                std::chrono::duration_cast<std::chrono::microseconds>(
                    std::chrono::steady_clock::now().time_since_epoch()).count());
        }

        struct QdiscParams {
            UInt32 buckets         = 1024;
            UInt32 max_flow_queue  = 100;
            UInt32 max_global_queue = 10000;
            bool   pacing_enabled  = true;
            UInt32 target_us       = 5000;
            UInt32 interval_us     = 100000;
        };

        class XtcpQdisc;

        struct XtcpQdiscOps {
            const char* name = NULLPTR;
            int (*init)(XtcpQdisc* q, const QdiscParams* params) = NULLPTR;
            void (*destroy)(XtcpQdisc* q) = NULLPTR;
            int (*enqueue)(XtcpQdisc* q, UInt64 flow_id, buf::BufRef&& packet) = NULLPTR;
            buf::BufRef (*dequeue)(XtcpQdisc* q, TimePoint now, TimePoint* next_pacing) = NULLPTR;
            bool (*has_backlog)(const XtcpQdisc* q) = NULLPTR;
            int (*change)(XtcpQdisc* q, const QdiscParams* params) = NULLPTR;
            void (*reset)(XtcpQdisc* q) = NULLPTR;
            int (*set_pacing_rate)(XtcpQdisc* q, UInt64 flow_id, UInt64 rate_bps) = NULLPTR;
UInt64 (*get_pacing_rate)(const XtcpQdisc* q, UInt64 flow_id) = NULLPTR;
            int (*remove_flow)(XtcpQdisc* q, UInt64 flow_id) = NULLPTR;
            int (*enqueue_drain)(XtcpQdisc* q, UInt64 flow_id, buf::BufRef&& packet,
                                 TimePoint now, buf::BufRef* out,
                                 TimePoint* next_pacing) = NULLPTR;
        };

        class XtcpQdisc {
        public:
            const XtcpQdiscOps* ops = NULLPTR;
            QdiscParams         params;
            void*               private_data = NULLPTR;
            mutable std::mutex  syncobj_;
        };

        bool RegisterQdisc(const XtcpQdiscOps& ops) noexcept;
        bool UnregisterQdisc(const char* name) noexcept;
        const XtcpQdiscOps* FindQdisc(const char* name) noexcept;
        XtcpQdisc* CreateQdisc(const char* name, const QdiscParams& params) noexcept;
        void DestroyQdisc(XtcpQdisc* q) noexcept;

        void RegisterFqDefault() noexcept;
        void RegisterFqCoDel() noexcept;
        void RegisterCake() noexcept;
        void RegisterFifoSample() noexcept;
    }
}

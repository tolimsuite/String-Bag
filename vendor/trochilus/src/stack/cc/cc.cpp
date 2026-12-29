#include <xtcp/cc/cc.h>

#include <atomic>
#include <mutex>
#include <string>
#include <unordered_map>

namespace xtcp {
    namespace cc {
        namespace {
            std::mutex g_syncobj;
            std::unordered_map<std::string, XtcpCongestionOps> g_registry;
            std::atomic<bool> g_builtin_registered{false};
        }

        void RegisterBuiltinCc() noexcept {




            if (g_builtin_registered.load(std::memory_order_acquire)) {
                return;
            }
            RegisterKcc();
            RegisterBbrv1();
            RegisterCubic();
            g_builtin_registered.store(true, std::memory_order_release);
        }

        bool RegisterCongestionControl(const XtcpCongestionOps& ops) noexcept {
            if (NULLPTR == ops.name) {
                return false;
            }
            std::lock_guard<std::mutex> scope(g_syncobj);
            auto it = g_registry.find(ops.name);
            if (it != g_registry.end() && NULLPTR != it->second.name) {
                return false;
            }


            g_registry[ops.name] = ops;
            return true;
        }

        bool UnregisterCongestionControl(const char* name) noexcept {
            std::lock_guard<std::mutex> scope(g_syncobj);
            auto it = g_registry.find(NULLPTR != name ? name : "");
            if (it == g_registry.end()) {
                return false;
            }



            it->second.name = NULLPTR;
            return true;
        }

        const XtcpCongestionOps* FindCongestionControl(const char* name) noexcept {
            std::lock_guard<std::mutex> scope(g_syncobj);
            auto it = g_registry.find(NULLPTR != name ? name : "");
            if (it == g_registry.end() || NULLPTR == it->second.name) {
                return NULLPTR;
            }
            return &it->second;
        }

        bool GetCongestionControl(const char* name, XtcpCongestionOps& out) noexcept {
            std::lock_guard<std::mutex> scope(g_syncobj);
            auto it = g_registry.find(NULLPTR != name ? name : "");
            if (it == g_registry.end() || NULLPTR == it->second.name) {
                return false;
            }
            out = it->second;
            return true;
        }

        void ApplyRateSample(XtcpConnCc* sk, const XtcpCongestionOps* ops, const RateSample* rs,
                             UInt32 ack) noexcept {
            if (NULLPTR == sk || NULLPTR == ops || NULLPTR == rs) {
                return;
            }
            if (NULLPTR != ops->cong_control) {
                ops->cong_control(sk, rs);
                return;
            }

            if (NULLPTR != ops->pkts_acked && 0 < rs->rtt_us) {
                AckSample sample;
                sample.rtt_us = rs->rtt_us;
                sample.acked = rs->acked;
                sample.delivered = rs->delivered;
                sample.inflight = sk->inflight;
                ops->pkts_acked(sk, &sample);
            }
            if (NULLPTR != ops->cong_avoid) {





                ops->cong_avoid(sk, ack, rs->acked);
            }
        }
    }
}

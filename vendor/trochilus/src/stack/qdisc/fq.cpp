#include <xtcp/qdisc/qdisc.h>

#include <deque>
#include <list>
#include <unordered_map>

namespace xtcp {
    namespace qdisc {
        namespace {
            constexpr UInt32 kQuantum = 1500;

            struct FqFlow {
                UInt64              flow_id  = 0;
                UInt64              deficit  = 0;
                UInt64              pacing_rate = 0;
                TimePoint           next_time = 0;
                UInt32              segs     = 0;
                bool                in_active = false;
                std::deque<buf::BufRef> queue;
            };

            struct FqPrivate {
                QdiscParams params;
                std::list<FqFlow> flows;
                std::unordered_map<UInt64, std::list<FqFlow>::iterator> by_id;
                std::list<FqFlow*> active;
                std::unordered_map<UInt64, UInt64> pending_rates;
                size_t total_segs = 0;










                std::atomic<bool> has_work{false};

                UInt32 SegsOf(const buf::BufRef& pkt) const noexcept {
                    return (0 < pkt.Meta().segs) ? pkt.Meta().segs : 1;
                }
                FqFlow* Find(UInt64 flow_id) noexcept {
                    auto it = by_id.find(flow_id);
                    if (it == by_id.end()) {
                        return NULLPTR;
                    }
                    return &*it->second;
                }
                FqFlow* AcquireFlow(UInt64 flow_id) noexcept {
                    FqFlow* flow = Find(flow_id);
                    if (NULLPTR != flow) {
                        return flow;
                    }






                    try {
                        flows.emplace_back();
                    } catch (...) {
                        return NULLPTR;
                    }
                    FqFlow& f = flows.back();
                    f.flow_id = flow_id;
                    f.deficit = kQuantum;
                    try {
                        by_id.emplace(flow_id, std::prev(flows.end()));
                    } catch (...) {
                        flows.pop_back();
                        return NULLPTR;
                    }
                    try {
                        active.push_back(&f);
                        f.in_active = true;
                    } catch (...) {
                        by_id.erase(flow_id);
                        flows.pop_back();
                        return NULLPTR;
                    }


                    auto pit = pending_rates.find(flow_id);
                    if (pit != pending_rates.end()) {
                        f.pacing_rate = pit->second;
                        pending_rates.erase(pit);
                    }
                    return &f;
                }
                void DetachFromActive(FqFlow* flow) noexcept {
                    active.remove(flow);
                    flow->in_active = false;
                }
                void AttachToActive(FqFlow* flow) noexcept {


                    if (!flow->in_active) {
                        flow->in_active = true;
                        active.push_back(flow);
                    }
                }
            };

            int FqInit(XtcpQdisc* q, const QdiscParams* params) noexcept {
                FqPrivate* p = new (std::nothrow) FqPrivate();
                if (NULLPTR == p) {
                    return -1;
                }
                p->params = *params;
                if (0 == p->params.buckets) {
                    p->params.buckets = 1024;
                }
                q->private_data = p;
                return 0;
            }

            void FqDestroy(XtcpQdisc* q) noexcept {
                delete static_cast<FqPrivate*>(q->private_data);
                q->private_data = NULLPTR;
            }

            int FqEnqueue(XtcpQdisc* q, UInt64 flow_id, buf::BufRef&& packet) noexcept {
                std::lock_guard<std::mutex> scope(q->syncobj_);
                FqPrivate* p = static_cast<FqPrivate*>(q->private_data);



                if (NULLPTR == p || packet.IsEmpty() || 0 == packet.Len()) {
                    return -1;
                }
                const UInt32 segs = p->SegsOf(packet);
                FqFlow* flow = p->Find(flow_id);
                if (NULLPTR != flow && flow->segs + segs > p->params.max_flow_queue) {
                    return -1;
                }
                if (p->total_segs + segs > p->params.max_global_queue) {
                    return -1;
                }
                if (NULLPTR == flow) {
                    if (segs > p->params.max_flow_queue) {
                        return -1;
                    }
                    flow = p->AcquireFlow(flow_id);
                    if (NULLPTR == flow) {
                        return -1;
                    }
                }





                p->has_work.store(true, std::memory_order_release);
                flow->queue.push_back(std::move(packet));
                flow->segs += segs;
                p->total_segs += segs;
                p->AttachToActive(flow);
                return 0;
            }

            buf::BufRef FqDequeue(XtcpQdisc* q, TimePoint now, TimePoint* next_pacing) noexcept {







                FqPrivate* p = static_cast<FqPrivate*>(q->private_data);
                if (NULLPTR == p || !p->has_work.load(std::memory_order_acquire)) {
                    if (NULLPTR != next_pacing) {
                        *next_pacing = 0;
                    }
                    return buf::BufRef();
                }
                std::lock_guard<std::mutex> scope(q->syncobj_);
                if (p->active.empty()) {
                    if (NULLPTR != next_pacing) {
                        *next_pacing = 0;
                    }
                    return buf::BufRef();
                }
                if (NULLPTR != next_pacing) {
                    *next_pacing = 0;
                }
                const UInt32 rotation_limit = static_cast<UInt32>(p->active.size());
                for (UInt32 i = 0; i < rotation_limit; ++i) {
                    if (p->active.empty()) {
                        break;
                    }
                    FqFlow* flow = p->active.front();
                    p->active.pop_front();
                    flow->in_active = false;
                    if (flow->queue.empty()) {




                        continue;
                    }

                    if (p->params.pacing_enabled && 0 < flow->pacing_rate &&
                        now < flow->next_time) {
                        if (NULLPTR != next_pacing && (0 == *next_pacing || flow->next_time < *next_pacing)) {
                            *next_pacing = flow->next_time;
                        }
                        p->active.push_back(flow);
                        flow->in_active = true;
                        continue;
                    }
                    buf::BufRef& head = flow->queue.front();
                    const UInt32 len = head.Len();
                    const UInt32 segs = p->SegsOf(head);
                    if (flow->deficit < len) {
                        if (!p->params.pacing_enabled || 0 < flow->pacing_rate) {










                            flow->deficit += kQuantum;
                            if (NULLPTR != next_pacing) {
                                const TimePoint t = (flow->next_time > now) ? flow->next_time : now;
                                if (0 == *next_pacing || t < *next_pacing) {
                                    *next_pacing = t;
                                }
                            }
                            p->active.push_back(flow);
                            flow->in_active = true;
                            continue;
                        }







                        while (flow->deficit < len) {
                            flow->deficit += kQuantum;
                        }
                    }
                    flow->deficit -= len;
                    buf::BufRef out = std::move(head);
                    flow->queue.pop_front();
                    flow->segs -= segs;
                    p->total_segs -= segs;
                    if (0 == p->total_segs) {
                        p->has_work.store(false, std::memory_order_release);
                    }
                    if (p->params.pacing_enabled && 0 < flow->pacing_rate) {

                        flow->next_time = now + static_cast<TimePoint>(
                            (static_cast<UInt64>(len) * 8000000ull) / flow->pacing_rate);
                        if (NULLPTR != next_pacing) {


                            *next_pacing = (0 == *next_pacing || flow->next_time < *next_pacing) ?
                                flow->next_time : *next_pacing;
                        }
                    }
                    if (!flow->queue.empty()) {
                        p->active.push_back(flow);
                        flow->in_active = true;
                    }
                    return out;
                }
                return buf::BufRef();
            }

            int FqEnqueueDrain(XtcpQdisc* q, UInt64 flow_id, buf::BufRef&& packet,
                               TimePoint now, buf::BufRef* out, TimePoint* next_pacing) noexcept {









                std::lock_guard<std::mutex> scope(q->syncobj_);
                FqPrivate* p = static_cast<FqPrivate*>(q->private_data);
                if (NULLPTR != next_pacing) {
                    *next_pacing = 0;
                }
                if (NULLPTR != out) {
                    *out = buf::BufRef();
                }
                if (NULLPTR == p || packet.IsEmpty() || 0 == packet.Len()) {
                    return -1;
                }
                const UInt32 segs = p->SegsOf(packet);
                const bool was_empty = (0 == p->total_segs);
                FqFlow* flow = p->Find(flow_id);
                if (NULLPTR != flow && flow->segs + segs > p->params.max_flow_queue) {
                    return -1;
                }
                if (p->total_segs + segs > p->params.max_global_queue) {
                    return -1;
                }
                if (NULLPTR == flow) {
                    if (segs > p->params.max_flow_queue) {
                        return -1;
                    }
                    flow = p->AcquireFlow(flow_id);
                    if (NULLPTR == flow) {
                        return -1;
                    }
                }
                p->has_work.store(true, std::memory_order_release);
                flow->queue.push_back(std::move(packet));
                flow->segs += segs;
                p->total_segs += segs;
                p->AttachToActive(flow);
                if (!was_empty || NULLPTR == out) {
                    return 0;
                }

                if (p->params.pacing_enabled && 0 < flow->pacing_rate &&
                    now < flow->next_time) {

                    if (NULLPTR != next_pacing) {
                        *next_pacing = flow->next_time;
                    }
                    return 0;
                }
                const UInt32 len = flow->queue.front().Len();
                if (flow->deficit < len) {



                    while (flow->deficit < len) {
                        flow->deficit += kQuantum;
                    }
                }
                flow->deficit -= len;
                buf::BufRef fast = std::move(flow->queue.front());
                flow->queue.pop_front();
                flow->segs -= segs;
                p->total_segs -= segs;
                if (0 == p->total_segs) {
                    p->has_work.store(false, std::memory_order_release);
                }
                if (p->params.pacing_enabled && 0 < flow->pacing_rate) {
                    flow->next_time = now + static_cast<TimePoint>(
                        (static_cast<UInt64>(len) * 8000000ull) / flow->pacing_rate);
                }




                p->DetachFromActive(flow);
                *out = std::move(fast);
                return 0;
            }

            bool FqHasBacklog(const XtcpQdisc* q) noexcept {
                std::lock_guard<std::mutex> scope(q->syncobj_);
                const FqPrivate* p = static_cast<const FqPrivate*>(q->private_data);
                return NULLPTR != p && 0 < p->total_segs;
            }

            int FqChange(XtcpQdisc* q, const QdiscParams* params) noexcept {
                std::lock_guard<std::mutex> scope(q->syncobj_);
                FqPrivate* p = static_cast<FqPrivate*>(q->private_data);
                if (NULLPTR == p) {
                    return -1;
                }
                p->params = *params;
                return 0;
            }

            void FqReset(XtcpQdisc* q) noexcept {
                std::lock_guard<std::mutex> scope(q->syncobj_);
                FqPrivate* p = static_cast<FqPrivate*>(q->private_data);
                if (NULLPTR == p) {
                    return;
                }
                p->flows.clear();
                p->by_id.clear();
                p->active.clear();
                p->pending_rates.clear();
                p->total_segs = 0;
                p->has_work.store(false, std::memory_order_release);
            }

            int FqRemoveFlow(XtcpQdisc* q, UInt64 flow_id) noexcept {
                std::lock_guard<std::mutex> scope(q->syncobj_);
                FqPrivate* p = static_cast<FqPrivate*>(q->private_data);
                if (NULLPTR == p) {
                    return 0;
                }
                p->pending_rates.erase(flow_id);
                auto it = p->by_id.find(flow_id);
                if (it == p->by_id.end()) {
                    return 0;
                }
                FqFlow& flow = *it->second;






                const int dropped = static_cast<int>(flow.segs);
                p->total_segs -= flow.segs;
                p->active.remove(&flow);
                p->flows.erase(it->second);
                p->by_id.erase(it);
                if (0 == p->total_segs) {
                    p->has_work.store(false, std::memory_order_release);
                }
                return dropped;
            }

            int FqSetPacingRate(XtcpQdisc* q, UInt64 flow_id, UInt64 rate_bps) noexcept {
                std::lock_guard<std::mutex> scope(q->syncobj_);
                FqPrivate* p = static_cast<FqPrivate*>(q->private_data);
                if (NULLPTR == p) {
                    return -1;
                }
                FqFlow* flow = p->Find(flow_id);
                if (NULLPTR == flow) {






                    p->pending_rates[flow_id] = rate_bps;
                    return 0;
                }
                flow->pacing_rate = rate_bps;






                flow->next_time = 0;
                return 0;
            }

            UInt64 FqGetPacingRate(const XtcpQdisc* q, UInt64 flow_id) noexcept {
                std::lock_guard<std::mutex> scope(q->syncobj_);
                FqPrivate* p = static_cast<FqPrivate*>(q->private_data);
                if (NULLPTR == p) {
                    return 0;
                }
                FqFlow* flow = p->Find(flow_id);
                if (NULLPTR == flow) {
                    return 0;
                }
                return flow->pacing_rate;
            }

            const XtcpQdiscOps& FqOps() noexcept {
                static const XtcpQdiscOps ops = {
                    "fq",
                    FqInit,
                    FqDestroy,
                    FqEnqueue,
                    FqDequeue,
                    FqHasBacklog,
                    FqChange,
                    FqReset,
                    FqSetPacingRate,
                    FqGetPacingRate,
                    FqRemoveFlow,
                    FqEnqueueDrain,
                };
                return ops;
            }
        }

        void RegisterFqDefault() noexcept {
            RegisterQdisc(FqOps());
        }
    }
}


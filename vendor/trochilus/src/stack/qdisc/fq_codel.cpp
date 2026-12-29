#include <xtcp/qdisc/qdisc.h>

#include <deque>
#include <list>
#include <unordered_map>

namespace xtcp {
    namespace qdisc {
        namespace {
            constexpr UInt32 kQuantum      = 1514;

            struct CoDelState {
                bool       dropping      = false;
                UInt32     count         = 0;
                TimePoint  first_above   = 0;
                TimePoint  drop_next     = 0;
            };

            struct FlowEntry {
                bool                in_active = false;
                UInt64              flow_id = 0;
                UInt64              deficit = 0;
                UInt32              segs    = 0;
                std::deque<buf::BufRef> queue;
                std::deque<TimePoint>    enq_time;
                CoDelState          codel;
            };

            struct FqCoDelPrivate {
                QdiscParams params;
                std::list<FlowEntry> flows;
                std::unordered_map<UInt64, std::list<FlowEntry>::iterator> by_id;
                std::list<FlowEntry*> active;
                size_t total_segs = 0;
                std::atomic<bool> has_work{false};

                UInt32 SegsOf(const buf::BufRef& pkt) const noexcept {
                    return (0 < pkt.Meta().segs) ? pkt.Meta().segs : 1;
                }
                FlowEntry* Find(UInt64 flow_id) noexcept {
                    auto it = by_id.find(flow_id);
                    if (it == by_id.end()) {
                        return NULLPTR;
                    }
                    return &*it->second;
                }
                FlowEntry* AcquireFlow(UInt64 flow_id) noexcept {
                    FlowEntry* flow = Find(flow_id);
                    if (NULLPTR != flow) {
                        return flow;
                    }





                    try {
                        flows.emplace_back();
                    } catch (...) {
                        return NULLPTR;
                    }
                    FlowEntry& f = flows.back();
                    f.flow_id = flow_id;
                    f.deficit = kQuantum;
                    try {
                        by_id.emplace(flow_id, std::prev(flows.end()));
                    } catch (...) {
                        flows.pop_back();
                        return NULLPTR;
                    }
                    try {
                        f.in_active = true;
                        active.push_back(&f);
                    } catch (...) {
                        by_id.erase(flow_id);
                        flows.pop_back();
                        return NULLPTR;
                    }
                    return &f;
                }
                void AttachToActive(FlowEntry* flow) noexcept {


                    if (!flow->in_active) {
                        flow->in_active = true;
                        active.push_back(flow);
                    }
                }





                static void ResetCodel(CoDelState& cd) noexcept {
                    cd.dropping = false;
                    cd.count = 0;
                    cd.first_above = 0;
                    cd.drop_next = 0;
                }
            };

            static TimePoint CoDelControlLaw(TimePoint t, UInt32 count, UInt32 interval_us) noexcept {
                UInt32 shift = 0;
                while (count > 1) {
                    count >>= 1;
                    ++shift;
                }
                const UInt32 step = (shift < 31) ? (interval_us >> shift) : 0;
                return t + static_cast<TimePoint>(step);
            }

            int FqCoDelInit(XtcpQdisc* q, const QdiscParams* params) noexcept {
                FqCoDelPrivate* p = new (std::nothrow) FqCoDelPrivate();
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

            void FqCoDelDestroy(XtcpQdisc* q) noexcept {
                delete static_cast<FqCoDelPrivate*>(q->private_data);
                q->private_data = NULLPTR;
            }

            int FqCoDelEnqueue(XtcpQdisc* q, UInt64 flow_id, buf::BufRef&& packet) noexcept {
                std::lock_guard<std::mutex> scope(q->syncobj_);
                FqCoDelPrivate* p = static_cast<FqCoDelPrivate*>(q->private_data);
                if (NULLPTR == p || packet.IsEmpty() || 0 == packet.Len()) {
                    return -1;
                }
                const UInt32 segs = p->SegsOf(packet);
                FlowEntry* flow = p->Find(flow_id);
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
                const TimePoint now = NowUs();
                flow->queue.push_back(std::move(packet));
                flow->enq_time.push_back(now);
                flow->segs += segs;
                p->total_segs += segs;
                p->AttachToActive(flow);
                return 0;
            }

            int FqCoDelEnqueueDrain(XtcpQdisc* q, UInt64 flow_id, buf::BufRef&& packet,
                                    TimePoint now, buf::BufRef* out, TimePoint* next_pacing) noexcept {







                std::lock_guard<std::mutex> scope(q->syncobj_);
                FqCoDelPrivate* p = static_cast<FqCoDelPrivate*>(q->private_data);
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
                FlowEntry* flow = p->Find(flow_id);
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
                flow->enq_time.push_back(now);
                flow->segs += segs;
                p->total_segs += segs;
                p->AttachToActive(flow);
                if (!was_empty || NULLPTR == out) {
                    return 0;
                }

                const UInt32 len = flow->queue.front().Len();
                if (flow->deficit < len) {


                    flow->deficit += kQuantum;
                }
                flow->deficit -= len;
                buf::BufRef fast = std::move(flow->queue.front());
                flow->queue.pop_front();
                flow->enq_time.pop_front();
                flow->segs -= segs;
                p->total_segs -= segs;
                if (0 == p->total_segs) {
                    p->has_work.store(false, std::memory_order_release);
                }



                p->ResetCodel(flow->codel);
                flow->in_active = false;
                p->active.remove(flow);
                *out = std::move(fast);
                return 0;
            }

            buf::BufRef FqCoDelDequeue(XtcpQdisc* q, TimePoint now, TimePoint* next_pacing) noexcept {
                FqCoDelPrivate* p = static_cast<FqCoDelPrivate*>(q->private_data);
                if (NULLPTR == p || !p->has_work.load(std::memory_order_acquire)) {
                    if (NULLPTR != next_pacing) {
                        *next_pacing = 0;
                    }
                    return buf::BufRef();
                }
                std::lock_guard<std::mutex> scope(q->syncobj_);
                if (NULLPTR != next_pacing) {
                    *next_pacing = 0;
                }
                if (p->active.empty()) {
                    return buf::BufRef();
                }
                const UInt32 rotation_limit = static_cast<UInt32>(p->active.size());
                for (UInt32 i = 0; i < rotation_limit; ++i) {
                    if (p->active.empty()) {
                        break;
                    }
                    FlowEntry* flow = p->active.front();
                    p->active.pop_front();
                    flow->in_active = false;
                    if (flow->queue.empty()) {
                        continue;
                    }
                    const TimePoint enq = flow->enq_time.front();
                    const UInt32 sojourn = static_cast<UInt32>(
                        (now > enq) ? (now - enq) : 0);


                    const UInt32 target_us = (0 < p->params.target_us) ? p->params.target_us : 1;
                    const UInt32 interval_us = (0 < p->params.interval_us) ? p->params.interval_us : 1;
                    CoDelState& cd = flow->codel;
                    if (sojourn <= target_us) {



                        if (cd.dropping) {
                            cd.dropping = false;
                        }
                        cd.first_above = 0;
                        cd.count = 0;
                    } else if (sojourn > target_us) {




                        if (0 == cd.first_above) {
                            cd.first_above = now;
                        }
                    }
                    if (!cd.dropping && 0 != cd.first_above &&
                        sojourn > target_us && now - cd.first_above >= interval_us) {




                        cd.dropping = true;
                        cd.count = 1;
                        cd.drop_next = CoDelControlLaw(now, 1, interval_us);
                        buf::BufRef head = std::move(flow->queue.front());
                        flow->queue.pop_front();
                        flow->enq_time.pop_front();
                        const UInt32 segs = p->SegsOf(head);
                        flow->segs -= segs;
                        p->total_segs -= segs;
                        if (0 == p->total_segs) {
                            p->has_work.store(false, std::memory_order_release);
                        }
                        if (!flow->queue.empty()) {
                            p->AttachToActive(flow);
                        } else {
                            p->ResetCodel(flow->codel);
                        }



                        continue;
                    }
                    if (cd.dropping) {




                        if (now >= cd.drop_next) {
                            buf::BufRef head = std::move(flow->queue.front());
                            flow->queue.pop_front();
                            flow->enq_time.pop_front();
                            const UInt32 segs = p->SegsOf(head);
                            flow->segs -= segs;
                            p->total_segs -= segs;
                            if (0 == p->total_segs) {
                                p->has_work.store(false, std::memory_order_release);
                            }


                            cd.count += 1;
                            cd.drop_next = CoDelControlLaw(now, cd.count, interval_us);
                            if (!flow->queue.empty()) {
                                p->AttachToActive(flow);
                            } else {
                                p->ResetCodel(flow->codel);
                            }



                            continue;
                        }


                        buf::BufRef& head = flow->queue.front();
                        const UInt32 len = head.Len();
                        const UInt32 segs = p->SegsOf(head);
                        if (flow->deficit < len) {
                            flow->deficit += kQuantum;
                        }
                        flow->deficit -= len;
                        buf::BufRef out = std::move(head);
                        flow->queue.pop_front();
                        flow->enq_time.pop_front();
                        flow->segs -= segs;
                        p->total_segs -= segs;
                        if (0 == p->total_segs) {
                            p->has_work.store(false, std::memory_order_release);
                        }
                        if (!flow->queue.empty()) {
                            p->AttachToActive(flow);
                        } else {
                            p->ResetCodel(flow->codel);
                        }
                        return out;
                    }
                    buf::BufRef& head = flow->queue.front();
                    const UInt32 len = head.Len();
                    const UInt32 segs = p->SegsOf(head);
                    if (flow->deficit < len) {
                        flow->deficit += kQuantum;
                    }
                    flow->deficit -= len;
                    buf::BufRef out = std::move(head);
                    flow->queue.pop_front();
                    flow->enq_time.pop_front();
                    flow->segs -= segs;
                    p->total_segs -= segs;
                    if (0 == p->total_segs) {
                        p->has_work.store(false, std::memory_order_release);
                    }
                    if (!flow->queue.empty()) {
                        p->AttachToActive(flow);
                    } else {
                        p->ResetCodel(flow->codel);
                    }
                    return out;
                }
                return buf::BufRef();
            }

            bool FqCoDelHasBacklog(const XtcpQdisc* q) noexcept {
                std::lock_guard<std::mutex> scope(q->syncobj_);
                const FqCoDelPrivate* p = static_cast<const FqCoDelPrivate*>(q->private_data);
                return NULLPTR != p && 0 < p->total_segs;
            }

            int FqCoDelChange(XtcpQdisc* q, const QdiscParams* params) noexcept {
                std::lock_guard<std::mutex> scope(q->syncobj_);
                FqCoDelPrivate* p = static_cast<FqCoDelPrivate*>(q->private_data);
                if (NULLPTR == p) {
                    return -1;
                }
                p->params = *params;
                return 0;
            }

            void FqCoDelReset(XtcpQdisc* q) noexcept {
                std::lock_guard<std::mutex> scope(q->syncobj_);
                FqCoDelPrivate* p = static_cast<FqCoDelPrivate*>(q->private_data);
                if (NULLPTR == p) {
                    return;
                }
                p->flows.clear();
                p->by_id.clear();
                for (FlowEntry* af : p->active) {
                    af->in_active = false;
                }
                p->active.clear();
                p->total_segs = 0;
                p->has_work.store(false, std::memory_order_release);
            }

            int FqCoDelRemoveFlow(XtcpQdisc* q, UInt64 flow_id) noexcept {
                std::lock_guard<std::mutex> scope(q->syncobj_);
                FqCoDelPrivate* p = static_cast<FqCoDelPrivate*>(q->private_data);
                if (NULLPTR == p) {
                    return 0;
                }
                auto it = p->by_id.find(flow_id);
                if (it == p->by_id.end()) {
                    return 0;
                }
                FlowEntry& flow = *it->second;
                const int dropped = static_cast<int>(flow.segs);
                p->total_segs -= flow.segs;
                flow.in_active = false;
                p->active.remove(&flow);
                p->flows.erase(it->second);
                p->by_id.erase(it);
                if (0 == p->total_segs) {
                    p->has_work.store(false, std::memory_order_release);
                }
                return dropped;
            }

            const XtcpQdiscOps& FqCoDelOps() noexcept {
                static const XtcpQdiscOps ops = {
                    "fq_codel",
                    FqCoDelInit,
                    FqCoDelDestroy,
                    FqCoDelEnqueue,
                    FqCoDelDequeue,
                    FqCoDelHasBacklog,
                    FqCoDelChange,
                    FqCoDelReset,
                    NULLPTR,
                    NULLPTR,
                    FqCoDelRemoveFlow,
                    FqCoDelEnqueueDrain,
                };
                return ops;
            }
        }

        void RegisterFqCoDel() noexcept {
            RegisterQdisc(FqCoDelOps());
        }
    }
}

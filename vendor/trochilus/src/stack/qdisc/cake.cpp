#include <xtcp/qdisc/qdisc.h>

#include <deque>
#include <list>
#include <unordered_map>

namespace xtcp {
    namespace qdisc {
        namespace {
            constexpr UInt32 kQuantum      = 1514;
            constexpr UInt32 kBlueIncrement = 2;
            constexpr UInt32 kBlueDecrement = 32;

            struct Flow {
                bool                in_active = false;
                UInt64              flow_id = 0;
                UInt64              deficit = 0;
                UInt32              segs    = 0;
                std::deque<buf::BufRef> queue;
                std::deque<TimePoint>    enq_time;

                bool                dropping = false;
                UInt32              count = 0;
                TimePoint           first_above = 0;
                TimePoint           drop_next = 0;
                UInt32              blue_in = 0;
            };

            struct CakePrivate {
                QdiscParams params;
                std::list<Flow> flows;
                std::unordered_map<UInt64, std::list<Flow>::iterator> by_id;
                std::list<Flow*> active;
                size_t total_segs = 0;
                std::atomic<bool> has_work{false};

                UInt32 SegsOf(const buf::BufRef& pkt) const noexcept {
                    return (0 < pkt.Meta().segs) ? pkt.Meta().segs : 1;
                }
                Flow* Find(UInt64 flow_id) noexcept {
                    auto it = by_id.find(flow_id);
                    if (it == by_id.end()) {
                        return NULLPTR;
                    }
                    return &*it->second;
                }
                Flow* AcquireFlow(UInt64 flow_id) noexcept {
                    Flow* flow = Find(flow_id);
                    if (NULLPTR != flow) {
                        return flow;
                    }





                    try {
                        flows.emplace_back();
                    } catch (...) {
                        return NULLPTR;
                    }
                    Flow& f = flows.back();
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
                void AttachToActive(Flow* flow) noexcept {


                    if (!flow->in_active) {
                        flow->in_active = true;
                        active.push_back(flow);
                    }
                }




                static void ResetCobalt(Flow& f) noexcept {
                    f.dropping = false;
                    f.count = 0;
                    f.first_above = 0;
                    f.drop_next = 0;
                }
            };

            static TimePoint ControlLaw(TimePoint t, UInt32 count, UInt32 interval_us) noexcept {
                UInt32 shift = 0;
                UInt32 c = count;
                while (c > 1) {
                    c >>= 1;
                    ++shift;
                }
                return t + static_cast<TimePoint>(interval_us >> shift);
            }

            int CakeInit(XtcpQdisc* q, const QdiscParams* params) noexcept {
                CakePrivate* p = new (std::nothrow) CakePrivate();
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

            void CakeDestroy(XtcpQdisc* q) noexcept {
                delete static_cast<CakePrivate*>(q->private_data);
                q->private_data = NULLPTR;
            }

            int CakeEnqueue(XtcpQdisc* q, UInt64 flow_id, buf::BufRef&& packet) noexcept {
                std::lock_guard<std::mutex> scope(q->syncobj_);
                CakePrivate* p = static_cast<CakePrivate*>(q->private_data);
                if (NULLPTR == p || packet.IsEmpty() || 0 == packet.Len()) {
                    return -1;
                }
                const UInt32 segs = p->SegsOf(packet);
                Flow* flow = p->Find(flow_id);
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

            buf::BufRef CakeDequeue(XtcpQdisc* q, TimePoint now, TimePoint* next_pacing) noexcept {
                CakePrivate* p = static_cast<CakePrivate*>(q->private_data);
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
                    Flow* flow = p->active.front();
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



                    if (sojourn > target_us) {
                        if (0 == flow->first_above) {
                            flow->first_above = now;
                        }


                        if (flow->blue_in < 1000) {
                            flow->blue_in += kBlueIncrement;
                            if (flow->blue_in > 1000) {
                                flow->blue_in = 1000;
                            }
                        }
                    } else {


                        if (flow->blue_in > 0) {
                            flow->blue_in = (flow->blue_in < kBlueDecrement)
                                ? 0 : flow->blue_in - kBlueDecrement;
                        }
                        if (flow->dropping) {
                            flow->dropping = false;
                        }
                        flow->first_above = 0;
                        flow->count = 0;
                    }






                    if (0 < flow->blue_in) {
                        const UInt32 r = static_cast<UInt32>(
                            ((now >> 8) ^ static_cast<TimePoint>(flow->flow_id)) % 1000u);
                        if (r < flow->blue_in) {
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
                                p->ResetCobalt(*flow);
                            }
                            continue;
                        }
                    }

                    if (!flow->dropping && 0 != flow->first_above &&
                        sojourn > target_us && now - flow->first_above >= interval_us) {



                        flow->dropping = true;
                        flow->count = 1;
                        flow->drop_next = ControlLaw(now, 1, interval_us);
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
                            p->ResetCobalt(*flow);
                        }
                        continue;
                    }

                    if (flow->dropping && now >= flow->drop_next) {

                        buf::BufRef head = std::move(flow->queue.front());
                        flow->queue.pop_front();
                        flow->enq_time.pop_front();
                        const UInt32 segs = p->SegsOf(head);
                        flow->segs -= segs;
                        p->total_segs -= segs;
                        if (0 == p->total_segs) {
                            p->has_work.store(false, std::memory_order_release);
                        }
                        flow->count += 1;
                        flow->drop_next = ControlLaw(now, flow->count, interval_us);
                        if (!flow->queue.empty()) {
                            p->AttachToActive(flow);
                        } else {
                            p->ResetCobalt(*flow);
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
                        p->ResetCobalt(*flow);
                    }
                    return out;
                }
                return buf::BufRef();
            }

            bool CakeHasBacklog(const XtcpQdisc* q) noexcept {
                std::lock_guard<std::mutex> scope(q->syncobj_);
                const CakePrivate* p = static_cast<const CakePrivate*>(q->private_data);
                return NULLPTR != p && 0 < p->total_segs;
            }

            int CakeChange(XtcpQdisc* q, const QdiscParams* params) noexcept {
                std::lock_guard<std::mutex> scope(q->syncobj_);
                CakePrivate* p = static_cast<CakePrivate*>(q->private_data);
                if (NULLPTR == p) {
                    return -1;
                }
                p->params = *params;
                return 0;
            }

            void CakeReset(XtcpQdisc* q) noexcept {
                std::lock_guard<std::mutex> scope(q->syncobj_);
                CakePrivate* p = static_cast<CakePrivate*>(q->private_data);
                if (NULLPTR == p) {
                    return;
                }
                p->flows.clear();
                p->by_id.clear();
                for (Flow* af : p->active) { af->in_active = false; }
                p->active.clear();
                p->total_segs = 0;
                p->has_work.store(false, std::memory_order_release);
            }

            int CakeRemoveFlow(XtcpQdisc* q, UInt64 flow_id) noexcept {
                std::lock_guard<std::mutex> scope(q->syncobj_);
                CakePrivate* p = static_cast<CakePrivate*>(q->private_data);
                if (NULLPTR == p) {
                    return 0;
                }
                auto it = p->by_id.find(flow_id);
                if (it == p->by_id.end()) {
                    return 0;
                }
                Flow& flow = *it->second;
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

            const XtcpQdiscOps& CakeOps() noexcept {
                static const XtcpQdiscOps ops = {
                    "cake",
                    CakeInit,
                    CakeDestroy,
                    CakeEnqueue,
                    CakeDequeue,
                    CakeHasBacklog,
                    CakeChange,
                    CakeReset,
                    NULLPTR,
                    NULLPTR,
                    CakeRemoveFlow,
                    NULLPTR,
                };
                return ops;
            }
        }

        void RegisterCake() noexcept {
            RegisterQdisc(CakeOps());
        }
    }
}

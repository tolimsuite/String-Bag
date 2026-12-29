#include <xtcp/async/async.h>

#include <mutex>
#include <vector>

namespace xtcp {
    namespace async {
        namespace {











            std::mutex g_async_mutex;
        }

        AsyncStack::AsyncStack(ndi::Backend* backend) noexcept : stack_(backend) {




            stack_.SetStateHandler([this](UInt64 conn_id, core::TcpState state) {
                if (core::TcpState::kEstablished != state && core::TcpState::kClosed != state) {
                    return;
                }
                std::lock_guard<std::mutex> lock(g_async_mutex);
                auto it = pending_connects_.find(conn_id);
                if (it == pending_connects_.end()) {

                    return;
                }
                PendingConnect p = std::move(it->second);
                pending_connects_.erase(it);
                p.conn_id = conn_id;
                p.failed = (core::TcpState::kEstablished != state);
                connect_done_.push_back(std::move(p));
            });
        }

        void AsyncStack::AsyncConnect(const core::Endpoint& local, const core::Endpoint& remote,
                                      ConnectHandler cb) noexcept {
            if (!cb) {
                return;
            }
            const UInt64 id = stack_.Connect(local, remote);
            if (0 == id) {

                PendingConnect p;
                p.cb = std::move(cb);
                p.conn_id = 0;
                p.failed = true;
                std::lock_guard<std::mutex> lock(g_async_mutex);
                connect_done_.push_back(std::move(p));
                return;
            }
            PendingConnect p;
            p.cb = std::move(cb);
            p.conn_id = id;
            p.failed = false;
            std::lock_guard<std::mutex> lock(g_async_mutex);
            pending_connects_[id] = std::move(p);
        }

        bool AsyncStack::AsyncListen(const core::Endpoint& local, AcceptHandler cb) noexcept {
            if (!cb) {
                return false;
            }
            if (!stack_.Listen(local)) {





                return false;
            }





            const UInt64 key = EndpointKey(local);
            {
                std::lock_guard<std::mutex> lock(g_async_mutex);
                accept_cbs_[key] = std::move(cb);
            }


            stack_.StartMimt([this](std::shared_ptr<mimt::MimtFlow> flow) {

                std::lock_guard<std::mutex> lock(g_async_mutex);
                accept_done_.push_back(AcceptEntry{
                    flow->ListenerKey(),
                    [flow](AcceptHandler h) { h(flow); },
                });
            });
            return true;
        }

        bool AsyncStack::AsyncStopListen(const core::Endpoint& local) noexcept {






            const UInt64 key = EndpointKey(local);
            bool had_cb = false;
            {
                std::lock_guard<std::mutex> lock(g_async_mutex);
                had_cb = (0 < accept_cbs_.erase(key));
            }
            const bool stopped = stack_.StopListen(local);
            return had_cb || stopped;
        }

        UInt32 AsyncStack::Poll() noexcept {
            UInt32 fired = stack_.DispatchMimt();








            std::vector<UInt64> candidates;
            {
                std::lock_guard<std::mutex> lock(g_async_mutex);
                candidates.reserve(pending_connects_.size());
                for (const auto& kv : pending_connects_) {
                    candidates.push_back(kv.first);
                }
            }
            for (UInt64 id : candidates) {
                const core::TcpState state = stack_.ConnectionState(id);
                if (core::TcpState::kEstablished != state && core::TcpState::kClosed != state) {
                    continue;
                }
                std::lock_guard<std::mutex> lock(g_async_mutex);
                auto it = pending_connects_.find(id);
                if (it == pending_connects_.end()) {
                    continue;
                }
                PendingConnect p = std::move(it->second);
                pending_connects_.erase(it);
                p.conn_id = id;
                p.failed = (core::TcpState::kClosed == state);
                connect_done_.push_back(std::move(p));
            }


            std::deque<PendingConnect> connects;
            {
                std::lock_guard<std::mutex> lock(g_async_mutex);
                connects.swap(connect_done_);
            }
            for (PendingConnect& p : connects) {
                if (p.cb) {
                    p.cb(p.failed ? Result::kClosed : Result::kOk, p.conn_id);
                    ++fired;
                }
            }



            std::deque<AcceptEntry> accepts;
            std::vector<AcceptHandler> handlers;
            {
                std::lock_guard<std::mutex> lock(g_async_mutex);
                accepts.swap(accept_done_);
                handlers.reserve(accepts.size());
                for (const AcceptEntry& entry : accepts) {
                    auto it = accept_cbs_.find(entry.key);
                    handlers.push_back((it == accept_cbs_.end()) ? AcceptHandler()
                                                                 : it->second);
                }
            }
            for (size_t i = 0; i < accepts.size(); ++i) {
                if (accepts[i].dispatch && handlers[i]) {
                    accepts[i].dispatch(handlers[i]);
                    ++fired;
                }
            }
            return fired;
        }
    }
}

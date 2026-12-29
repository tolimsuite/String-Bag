#pragma once

#include <xtcp/stdafx.h>
#include <xtcp/ndi.h>
#include <xtcp/core/stack.h>
#include <xtcp/mimt/mimt.h>

#include <deque>
#include <memory>
#include <unordered_map>

namespace xtcp {
    namespace async {
        using xtcp::mimt::Result;

        typedef std::function<void(Result ec, UInt64 conn_id)> ConnectHandler;
        typedef std::function<void(std::shared_ptr<mimt::MimtFlow> flow)> AcceptHandler;

        class AsyncStack {
        public:
            explicit AsyncStack(ndi::Backend* backend) noexcept;
            virtual ~AsyncStack() noexcept = default;

            void AsyncConnect(const core::Endpoint& local, const core::Endpoint& remote,
                              ConnectHandler cb) noexcept;
            bool AsyncListen(const core::Endpoint& local, AcceptHandler cb) noexcept;
            bool AsyncStopListen(const core::Endpoint& local) noexcept;
            void OnPacket(buf::BufRef&& packet) noexcept { stack_.OnPacket(std::move(packet)); }
            UInt32 Poll() noexcept;
            XtcpStack& Stack() noexcept { return stack_; }

        private:
            struct PendingConnect {
                ConnectHandler cb;
                UInt64         conn_id = 0;
                bool           failed  = false;
            };
            typedef std::function<void(AcceptHandler)> AcceptDispatch;
            struct AcceptEntry {
                UInt64        key = 0;
                AcceptDispatch dispatch;
            };

            XtcpStack   stack_;
            std::deque<PendingConnect> connect_done_;
            std::deque<AcceptEntry>     accept_done_;
            std::unordered_map<UInt64, PendingConnect> pending_connects_;
            std::unordered_map<UInt64, AcceptHandler> accept_cbs_;
        };
    }
}

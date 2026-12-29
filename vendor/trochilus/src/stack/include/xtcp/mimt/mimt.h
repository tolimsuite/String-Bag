#pragma once

#include <xtcp/stdafx.h>
#include <xtcp/core/tcp.h>

#include <deque>
#include <functional>
#include <mutex>
#include <vector>

namespace xtcp {
    namespace mimt {
        enum class Result : Int32 {
            kOk        = 0,
            kWouldBlock = -1,
            kInvalid   = -2,
            kClosed    = -3,
            kInFlight  = -4,
            kNoBuffer  = -5,
        };

        typedef std::function<void(Result ec, UInt32 bytes)> ReadHandler;
        typedef std::function<void(Result ec, UInt32 bytes)> WriteHandler;
        typedef std::function<void(Result ec)> CloseHandler;
        typedef std::function<void(const Byte* data, UInt32 len)> RxSource;

        class MimtFlow {
        public:
            MimtFlow() = default;
            virtual ~MimtFlow() noexcept = default;

            MimtFlow(const MimtFlow&) = delete;
            MimtFlow& operator=(const MimtFlow&) = delete;

            Result AsyncRead(void* buf, UInt32 len, ReadHandler cb) noexcept;
            Result AsyncWrite(const void* buf, UInt32 len, WriteHandler cb) noexcept;
            Result AsyncClose(CloseHandler cb) noexcept;
            Result OnData(const Byte* data, UInt32 len) noexcept;
            UInt32 Dispatch() noexcept;
            void SetWriteSink(std::function<bool(const Byte*, UInt32)> sink) noexcept {
                write_sink_ = std::move(sink);
            }

            bool IsClosed() const noexcept { return closed_; }
            void Close() noexcept;

            void SetListenerKey(UInt64 key) noexcept { listener_key_ = key; }
            UInt64 ListenerKey() const noexcept { return listener_key_; }

            void SetOrigin(UInt64 conn_id, const core::Endpoint& local,
                           const core::Endpoint& remote) noexcept {
                conn_id_ = conn_id;
                local_ = local;
                remote_ = remote;
            }
            UInt64 ConnId() const noexcept { return conn_id_; }
            const core::Endpoint& Local() const noexcept { return local_; }
            const core::Endpoint& Remote() const noexcept { return remote_; }

        private:
            struct PendingRead {
                void*       buf = NULLPTR;
                UInt32      len = 0;
                ReadHandler cb;
            };
            struct PendingWrite {
                std::vector<Byte> data;
                UInt32            offset = 0;
                WriteHandler      cb;
            };
            struct PendingClose {
                CloseHandler cb;
            };

            bool DispatchRead() noexcept;
            bool DispatchWrite() noexcept;
            bool DispatchClose() noexcept;

            std::deque<std::vector<Byte>> rx_queue_;
            UInt32        rx_queued_ = 0;
            PendingRead   pending_read_;
            bool          read_pending_ = false;
            std::deque<PendingWrite> write_queue_;
            bool          write_pending_ = false;
            PendingClose  pending_close_;
            bool          close_pending_ = false;
            std::function<bool(const Byte*, UInt32)> write_sink_;
            bool          closed_ = false;
            UInt64        listener_key_ = 0;
            UInt64        conn_id_ = 0;
            core::Endpoint local_{};
            core::Endpoint remote_{};
            mutable std::mutex sync_;
        };
    }
}

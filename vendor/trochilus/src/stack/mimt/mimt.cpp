#include <xtcp/mimt/mimt.h>

#include <mutex>

namespace {
    constexpr UInt32 kRxQueueByteCap = 1U * 1024U * 1024U;
    constexpr UInt32 kWriteQueueCap = 16;
}

namespace xtcp {
    namespace mimt {
        Result MimtFlow::OnData(const Byte* data, UInt32 len) noexcept {
            std::lock_guard<std::mutex> scope(sync_);
            if (closed_) {
                return Result::kClosed;
            }
            if (0 == len) {
                return Result::kOk;
            }
            if (len > kRxQueueByteCap) {
                return Result::kNoBuffer;
            }
            if (rx_queued_ + len > kRxQueueByteCap) {
                return Result::kNoBuffer;
            }
            std::vector<Byte> chunk(data, data + len);
            rx_queue_.push_back(std::move(chunk));
            rx_queued_ += len;
            return Result::kOk;
        }

        Result MimtFlow::AsyncRead(void* buf, UInt32 len, ReadHandler cb) noexcept {
            std::lock_guard<std::mutex> scope(sync_);
            if (closed_) {
                return Result::kClosed;
            }
            if (read_pending_) {
                return Result::kInFlight;
            }
            if (NULLPTR == buf || 0 == len || !cb) {
                return Result::kInvalid;
            }


            PendingRead p;
            p.buf = buf;
            p.len = len;
            p.cb = std::move(cb);
            pending_read_ = std::move(p);
            read_pending_ = true;
            return Result::kOk;
        }

        Result MimtFlow::AsyncWrite(const void* buf, UInt32 len, WriteHandler cb) noexcept {
            std::lock_guard<std::mutex> scope(sync_);
            if (closed_) {
                return Result::kClosed;
            }




            if (write_queue_.size() >= kWriteQueueCap) {
                return Result::kInFlight;
            }
            if (NULLPTR == buf || 0 == len || !cb) {
                return Result::kInvalid;
            }
            PendingWrite p;
            p.data.assign(static_cast<const Byte*>(buf), static_cast<const Byte*>(buf) + len);
            p.cb = std::move(cb);
            write_queue_.push_back(std::move(p));
            write_pending_ = true;
            return Result::kOk;
        }

        Result MimtFlow::AsyncClose(CloseHandler cb) noexcept {
            std::unique_lock<std::mutex> scope(sync_);





            if (closed_) {






                CloseHandler done = std::move(cb);
                scope.unlock();
                if (done) {
                    done(Result::kClosed);
                }
                return Result::kOk;
            }
            if (close_pending_) {
                return Result::kInFlight;
            }
            PendingClose p;
            p.cb = std::move(cb);
            pending_close_ = std::move(p);
            close_pending_ = true;
            return Result::kOk;
        }

        bool MimtFlow::DispatchRead() noexcept {
            ReadHandler cb;
            UInt32 n = 0;
            bool fired = false;
            {
                std::lock_guard<std::mutex> scope(sync_);
                if (!read_pending_ || !pending_read_.cb) {
                    return false;
                }
                if (rx_queue_.empty()) {
                    return false;
                }











                UInt32 done = 0;
                while (done < pending_read_.len && !rx_queue_.empty()) {
                    std::vector<Byte>& front = rx_queue_.front();
                    const UInt32 take = static_cast<UInt32>(front.size()) <
                                                (pending_read_.len - done)
                                            ? static_cast<UInt32>(front.size())
                                            : (pending_read_.len - done);
                    std::memcpy(static_cast<Byte*>(pending_read_.buf) + done,
                                front.data(), take);
                    done += take;
                    rx_queued_ -= take;
                    if (take == front.size()) {
                        rx_queue_.pop_front();
                    } else {
                        front.erase(front.begin(), front.begin() + take);
                    }
                }
                n = done;
                cb = std::move(pending_read_.cb);
                pending_read_.cb = NULLPTR;
                read_pending_ = false;
                fired = true;
            }
            if (fired && cb) {
                cb(Result::kOk, n);
            }
            return fired;
        }

        bool MimtFlow::DispatchWrite() noexcept {
            struct Completion {
                WriteHandler cb;
                Result       r;
                UInt32       n;
            };
            std::vector<Completion> completions;
            bool fired = false;








            std::deque<PendingWrite> outs;
            {
                std::lock_guard<std::mutex> scope(sync_);
                if (!write_pending_) {
                    return false;
                }
                if (write_queue_.empty() || !write_sink_) {









                    while (!write_queue_.empty()) {
                        WriteHandler cb = std::move(write_queue_.front().cb);
                        write_queue_.pop_front();
                        write_pending_ = !write_queue_.empty();
                        if (cb) {
                            completions.push_back({std::move(cb), closed_ ? Result::kClosed : Result::kWouldBlock, 0});
                            fired = true;
                        }
                    }
                } else {
                    outs.swap(write_queue_);
                    write_pending_ = false;
                }
            }
            if (outs.empty()) {
                for (Completion& c : completions) {
                    if (c.cb) {
                        c.cb(c.r, c.n);
                    }
                }
                return fired;
            }

            bool sink_ok = true;
            while (!outs.empty() && sink_ok) {
                PendingWrite& front = outs.front();
                const UInt32 n = static_cast<UInt32>(front.data.size() - front.offset);
                sink_ok = write_sink_(front.data.data() + front.offset, n);
                if (sink_ok) {
                    completions.push_back({std::move(front.cb), Result::kOk, n});
                    outs.pop_front();
                    fired = true;
                }
            }
            if (!outs.empty() && !sink_ok) {


                std::lock_guard<std::mutex> scope(sync_);
                while (!outs.empty()) {
                    PendingWrite& front = outs.front();
                    if (front.cb) {
                        completions.push_back({std::move(front.cb), closed_ ? Result::kClosed : Result::kWouldBlock, 0});
                        fired = true;
                    }
                    outs.pop_front();
                }
            }
            for (Completion& c : completions) {
                if (c.cb) {
                    c.cb(c.r, c.n);
                }
            }
            return fired;
        }

        void MimtFlow::Close() noexcept {







            struct Completion {
                ReadHandler  rd;
                WriteHandler wr;
                CloseHandler cl;
                Result       r;
                UInt32       n;
            };
            std::vector<Completion> completions;
            {
                std::lock_guard<std::mutex> scope(sync_);
                if (closed_) {
                    return;
                }
                closed_ = true;
                if (read_pending_ && pending_read_.cb) {
                    ReadHandler cb = std::move(pending_read_.cb);
                    pending_read_.cb = NULLPTR;
                    read_pending_ = false;
                    completions.push_back({std::move(cb), NULLPTR, NULLPTR, Result::kClosed, 0});
                }
                while (!write_queue_.empty()) {
                    WriteHandler cb = std::move(write_queue_.front().cb);
                    write_queue_.pop_front();
                    write_pending_ = !write_queue_.empty();
                    if (cb) {
                        completions.push_back({NULLPTR, std::move(cb), NULLPTR, Result::kClosed, 0});
                    }
                }
                rx_queue_.clear();
                rx_queued_ = 0;
                if (close_pending_) {
                    close_pending_ = false;
                    CloseHandler cb = std::move(pending_close_.cb);
                    pending_close_.cb = NULLPTR;
                    if (cb) {
                        completions.push_back({NULLPTR, NULLPTR, std::move(cb), Result::kOk, 0});
                    }
                }
            }
            for (Completion& c : completions) {
                if (c.rd) {
                    c.rd(c.r, c.n);
                } else if (c.wr) {
                    c.wr(c.r, c.n);
                } else if (c.cl) {
                    c.cl(c.r);
                }
            }
        }

        bool MimtFlow::DispatchClose() noexcept {
            bool was_pending = false;
            {
                std::lock_guard<std::mutex> scope(sync_);
                was_pending = close_pending_;
            }
            if (was_pending) {
                Close();
            }
            return was_pending;
        }

        UInt32 MimtFlow::Dispatch() noexcept {
            UInt32 fired = 0;
            if (DispatchRead()) ++fired;
            if (DispatchWrite()) ++fired;
            if (DispatchClose()) ++fired;
            return fired;
        }
    }
}

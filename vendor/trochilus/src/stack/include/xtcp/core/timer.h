#pragma once

#include <xtcp/stdafx.h>

#include <functional>
#include <queue>
#include <unordered_set>
#include <vector>

namespace xtcp {
    namespace core {
        typedef UInt64 TimePoint;
        typedef UInt64 TimerId;

        typedef std::function<void()> TimerCallback;

        class TimerWheel {
        public:
            TimerWheel() = default;
            virtual ~TimerWheel() noexcept = default;

            TimerId Add(TimePoint due, TimerCallback cb) noexcept;
            void Remove(TimerId id) noexcept;
            size_t AdvanceTo(TimePoint now) noexcept;
            size_t Size() const noexcept { return live_; }

        private:
            struct Entry {
                TimePoint due;
                UInt64    seq;
                TimerCallback cb;
                bool operator>(const Entry& rhs) const {
                    if (due != rhs.due) {
                        return due > rhs.due;
                    }
                    return seq > rhs.seq;
                }
            };

            std::priority_queue<Entry, std::vector<Entry>, std::greater<Entry>> heap_;
            std::unordered_set<UInt64> cancel_set_;
            UInt64 next_seq_ = 0;
            size_t live_     = 0;
        };
    }
}

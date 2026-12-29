#pragma once

#include <xtcp/stdafx.h>
#include <xtcp/core/mempool.h>
#include <xtcp/core/timer.h>

namespace xtcp {
    namespace core {
        typedef UInt64 ConnId;

        struct FlowKey {
            Byte    addr_family = 0;
            UInt32  saddr[4]    = { 0, 0, 0, 0 };
            UInt32  daddr[4]    = { 0, 0, 0, 0 };
            UInt16  sport       = 0;
            UInt16  dport       = 0;

            bool operator==(const FlowKey& rhs) const noexcept {
                return addr_family == rhs.addr_family &&
                       sport == rhs.sport && dport == rhs.dport &&
                       saddr[0] == rhs.saddr[0] && saddr[1] == rhs.saddr[1] &&
                       saddr[2] == rhs.saddr[2] && saddr[3] == rhs.saddr[3] &&
                       daddr[0] == rhs.daddr[0] && daddr[1] == rhs.daddr[1] &&
                       daddr[2] == rhs.daddr[2] && daddr[3] == rhs.daddr[3];
            }
        };

        class Shard {
        public:
            Shard(UInt32 flow_capacity, UInt32 pool_blocks) noexcept;
            virtual ~Shard() noexcept;

            bool AddFlow(const FlowKey& key, ConnId conn_id) noexcept;
            ConnId Lookup(const FlowKey& key) const noexcept;
            bool RemoveFlow(const FlowKey& key) noexcept;
            size_t FlowCount() const noexcept { return flow_count_; }
            Mempool& Pool() noexcept { return pool_; }
            TimerWheel& Timers() noexcept { return timers_; }
            size_t AdvanceTime(TimePoint now) noexcept { return timers_.AdvanceTo(now); }

        private:
            struct Slot {
                FlowKey key;
                ConnId  conn_id   = 0;
                bool    tombstone = false;
            };

            static constexpr UInt32 kMinCapacity = 16;
            static constexpr Double kMaxLoadFactor = 0.70;
            static constexpr UInt32 kTombstoneThreshold = 4;

            UInt32 Hash(const FlowKey& key) const noexcept;
            void Grow() noexcept;
            void Compact() noexcept;

            Slot*       table_      = NULLPTR;
            UInt32      capacity_   = 0;
            UInt32      mask_       = 0;
            size_t      flow_count_ = 0;
            UInt32      tomb_count_ = 0;
            Mempool     pool_;
            TimerWheel  timers_;
        };
    }
}

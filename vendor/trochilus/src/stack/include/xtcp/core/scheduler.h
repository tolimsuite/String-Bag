#pragma once

#include <xtcp/stdafx.h>
#include <xtcp/buf/bufref.h>
#include <xtcp/core/shard.h>
#include <xtcp/core/tcp.h>

#include <atomic>
#include <mutex>
#include <unordered_map>
#include <vector>

namespace xtcp {
    namespace core {
        typedef UInt64 ConnId;

        namespace scheduler_hash {
            inline UInt64 HashFlowKey(const FlowKey& key) noexcept {
                UInt64 h = static_cast<UInt64>(key.addr_family);
                h = h * 31 + key.saddr[0];
                h = h * 31 + key.saddr[1];
                h = h * 31 + key.saddr[2];
                h = h * 31 + key.saddr[3];
                h = h * 31 + key.daddr[0];
                h = h * 31 + key.daddr[1];
                h = h * 31 + key.daddr[2];
                h = h * 31 + key.daddr[3];
                h = h * 31 + key.sport;
                h = h * 31 + key.dport;
                return h;
            }
        }

        struct FlowKeyHash {
            size_t operator()(const FlowKey& key) const noexcept {
                return static_cast<size_t>(scheduler_hash::HashFlowKey(key));
            }
        };

        class MpscQueue {
        public:
            MpscQueue(UInt32 capacity) noexcept;
            virtual ~MpscQueue() noexcept;

            bool Push(buf::BufRef&& packet) noexcept;
            buf::BufRef Pop() noexcept;
            UInt32 Size() const noexcept;
            bool IsEmpty() const noexcept { return 0 == Size(); }

        private:
            struct Node {
                buf::BufRef packet;
                std::atomic<Node*> next = NULLPTR;
            };

            std::atomic<Node*> head_;
            std::atomic<Node*> tail_;
            std::atomic<UInt32> count_ = 0;
            UInt32 capacity_ = 0;
        };

        class Scheduler {
        public:
            Scheduler(UInt32 shard_count, UInt32 flow_capacity, UInt32 pool_blocks) noexcept;
            virtual ~Scheduler() noexcept;

            UInt32 PlaceNewFlow() noexcept;
            UInt32 Route(const FlowKey& key) noexcept;
            void RegisterFlow(const FlowKey& key, UInt32 shard) noexcept;
            void UnregisterFlow(const FlowKey& key) noexcept;
            bool Deliver(const FlowKey& key, buf::BufRef&& packet) noexcept;
            buf::BufRef Poll(UInt32 shard) noexcept;

            UInt32 ShardCount() const noexcept { return shard_count_; }
            Shard& GetShard(UInt32 index) noexcept {
                if (index >= static_cast<UInt32>(shards_.size())) {
                    index = 0;
                }
                if (shards_.empty()) {
                    static Shard kEmptyShard(0, 0);
                    return kEmptyShard;
                }
                return *shards_[index];
            }
            static TcpConn::ConnCheckpoint Checkpoint(const TcpConn& conn) noexcept;
            static void Restore(TcpConn& conn, const TcpConn::ConnCheckpoint& ckpt) noexcept;

        private:
            UInt32  shard_count_ = 0;
            std::vector<Shard*> shards_;
            std::vector<MpscQueue*> inboxes_;
            std::vector<UInt32> route_counts_;
            std::mutex route_lock_;
            std::unordered_map<FlowKey, UInt32, FlowKeyHash> routes_;
        };
    }
}

namespace std {
    template <>
    struct hash<xtcp::core::FlowKey> {
        size_t operator()(const xtcp::core::FlowKey& key) const noexcept {
            return static_cast<size_t>(xtcp::core::scheduler_hash::HashFlowKey(key));
        }
    };
}

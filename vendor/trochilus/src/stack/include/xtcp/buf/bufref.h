#pragma once

#include <xtcp/stdafx.h>

#include <atomic>
#include <mutex>
#include <memory>

namespace xtcp {
    namespace buf {
        constexpr UInt32 kHeaderBytes = 16;
        constexpr UInt32 kMaxPoolPayload = 32768 - kHeaderBytes;
        struct SegMeta {
            UInt32 gso_size = 0;
            UInt16 mss      = 0;
            UInt16 segs     = 0;
        };

        class BufPool {
        public:
            BufPool(UInt32 block_size, UInt32 block_count) noexcept;
            virtual ~BufPool() noexcept;
            Byte* Acquire() noexcept;
            void Release(Byte* payload) noexcept;
            UInt32 BlockSize() const noexcept { return block_size_; }
            UInt32 Capacity() const noexcept { return block_count_; }
            UInt32 FreeCount() const noexcept { return free_count_.load(std::memory_order_relaxed); }
            bool IsDestroyed() const noexcept { return destroyed_.load(std::memory_order_acquire); }
            void MarkDestroyed() noexcept { destroyed_.store(true, std::memory_order_release); }
            void ResetDestroyed() noexcept { destroyed_.store(false, std::memory_order_release); }
            void FlushToGlobal(Byte* const* payloads, UInt32 count) noexcept;
            static BufPool* NewHeapOverflow(UInt32 block_size) noexcept;
            bool IsHeapOverflow() const noexcept { return heap_overflow_; }

        private:
            Byte*                   arena_       = NULLPTR;
            bool                    heap_overflow_ = false;
            std::atomic<void*>      free_list_   = NULLPTR;
            std::atomic<UInt32>     free_count_  = 0;
            UInt32                  block_size_  = 0;
            UInt32                  block_count_ = 0;
            UInt32                  index_       = 0;
            std::atomic<bool>       destroyed_   = false;
            mutable std::mutex      sync_;
            friend struct BufPoolLocal;
        };

        class BufRef {
        public:
            BufRef() noexcept = default;





            ~BufRef() noexcept;
            BufRef(const BufRef&) = delete;
            BufRef& operator=(const BufRef&) = delete;
            BufRef(BufRef&& other) noexcept;
            BufRef& operator=(BufRef&& other) noexcept;

            static BufRef Acquire(UInt32 min_size) noexcept;
            BufRef Clone() noexcept {
                BufRef copy;
                copy.pool_ = pool_;
                copy.refs_ = refs_;
                copy.data_ = data_;
                copy.capacity_ = capacity_;
                copy.len_ = len_;
                copy.meta_ = meta_;
                if (NULLPTR != refs_) {







                    refs_->fetch_add(1, std::memory_order_relaxed);
                }
                return copy;
            }
            void Ref() noexcept;
            void Unref() noexcept;
            Byte* Data() noexcept { return data_; }
            const Byte* Data() const noexcept { return data_; }
            UInt32 Capacity() const noexcept { return capacity_; }
            UInt32 Len() const noexcept { return len_; }
            void SetLen(UInt32 len) noexcept { len_ = (len <= capacity_) ? len : capacity_; }
            UInt32 UseCount() const noexcept;
            SegMeta& Meta() noexcept { return meta_; }
            const SegMeta& Meta() const noexcept { return meta_; }
            bool IsEmpty() const noexcept { return NULLPTR == data_; }

        private:
            static BufRef AcquireFrom(BufPool& pool, Byte* payload) noexcept;
            static Byte* AcquireArena(UInt32 min_size, bool tx_class, BufPool*& selected) noexcept;
            void Release() noexcept;

            BufPool*    pool_     = NULLPTR;
            std::atomic<UInt32>* refs_ = NULLPTR;
            Byte*       data_     = NULLPTR;
            UInt32      capacity_ = 0;
            UInt32      len_      = 0;
            SegMeta     meta_;
        };

        void InitPools() noexcept;
        void ShutdownPools() noexcept;




        class TxWaiter {
        public:
            TxWaiter() noexcept = default;
            ~TxWaiter() noexcept;
            void Cancel() noexcept;
            void ReleaseUnused() noexcept;
            bool IsWaiting() const noexcept { return active_.load(std::memory_order_acquire); }
            TxWaiter(const TxWaiter&) = delete;
            TxWaiter& operator=(const TxWaiter&) = delete;
        private:
            friend class BufRef;
            void EnqueueNoLock(UInt32 size) noexcept;
            void UnlinkNoLock() noexcept;
            BufRef TakeGrant(UInt32 size) noexcept;
            std::atomic<bool> active_{false};
            std::atomic<bool> granted_{false};
            bool queued_ = false;
            UInt32 size_ = 0;
            UInt32 denials_ = 0;
            TxWaiter* prev_ = NULLPTR;
            TxWaiter* next_ = NULLPTR;
            BufRef ready_;
            std::unique_ptr<BufRef[]> extra_;
            UInt32 extra_count_ = 0;
        };

        class TxAcquireScope {
        public:
            explicit TxAcquireScope(TxWaiter* waiter = NULLPTR) noexcept;
            ~TxAcquireScope() noexcept;
            TxAcquireScope(const TxAcquireScope&) = delete;
            TxAcquireScope& operator=(const TxAcquireScope&) = delete;
        private:
            bool prev_ = false;
            TxWaiter* prev_waiter_ = NULLPTR;
        };

        struct PoolPressureStats {
            UInt64 tx_deferrals = 0;
            UInt64 heap_overflow_acquires = 0;
            UInt64 heap_overflow_denials = 0;
            UInt64 heap_overflow_bytes = 0;
            UInt64 heap_overflow_peak = 0;
        };
        PoolPressureStats GetPoolPressureStats() noexcept;

        constexpr UInt64 kHeapOverflowCapBytes = 8ull * 1024ull * 1024ull;
    }
}

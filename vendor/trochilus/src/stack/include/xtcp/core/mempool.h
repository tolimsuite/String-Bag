#pragma once

#include <xtcp/stdafx.h>

#include <vector>

namespace xtcp {
    namespace core {
        class Mempool {
        public:
            Mempool(UInt32 block_size, UInt32 block_count) noexcept;
            ~Mempool() noexcept;
            Mempool(const Mempool&) = delete;
            Mempool& operator=(const Mempool&) = delete;
            Mempool(Mempool&&) = delete;
            Mempool& operator=(Mempool&&) = delete;
            void* Alloc() noexcept;
            void Free(void* ptr) noexcept;
            UInt32 Capacity() const noexcept { return block_count_; }
            UInt32 FreeCount() const noexcept { return free_count_; }
            UInt32 BlockSize() const noexcept { return block_size_; }

        private:
            Byte*       arena_       = NULLPTR;
            void*       free_list_   = NULLPTR;
            UInt32      block_size_  = 0;
            UInt32      block_count_ = 0;
            UInt32      free_count_  = 0;
            std::vector<Byte> in_use_;
        };
    }
}

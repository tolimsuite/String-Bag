#pragma once

#include <xtcp/stdafx.h>

#include <atomic>
#include <cstring>

namespace xtcp {
    namespace zc {
        extern std::atomic<UInt64> g_memcpy_count;
        extern std::atomic<UInt64> g_memcpy_bytes;

        void Reset() noexcept;
        UInt64 Count() noexcept;
        UInt64 Bytes() noexcept;
        void* CountedMemcpy(void* dst, const void* src, UInt64 n) noexcept;
    }
}

#if defined(XTCP_ZC_PROBE)
void* xtcp_zc_memcpy(void* dst, const void* src, UInt64 n) noexcept;
#define memcpy xtcp_zc_memcpy
#endif

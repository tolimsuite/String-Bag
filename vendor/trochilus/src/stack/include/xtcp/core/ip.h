#pragma once

#include <xtcp/stdafx.h>
#include <xtcp/buf/bufref.h>

#include <array>
#include <map>
#include <unordered_map>

#if defined(XTCP_X86) && (defined(_MSC_VER) || defined(__GNUC__) || defined(__clang__))
#define XTCP_HAS_SSSE3_CODE 1
#define XTCP_HAS_AVX2_CODE 1
#if defined(_MSC_VER)
#define XTCP_TARGET_SSSE3
#define XTCP_TARGET_AVX2
#else
#define XTCP_TARGET_SSSE3 __attribute__((target("ssse3")))
#define XTCP_TARGET_AVX2 __attribute__((target("avx2")))
#endif
#endif

namespace xtcp {
    namespace core {
        struct Ip4Hdr {
            UInt32  src         = 0;
            UInt32  dst         = 0;
            Byte    proto       = 0;
            UInt16  payload_off = 0;
            UInt16  hdr_len     = 0;
            UInt16  total_len   = 0;
            UInt16  id          = 0;
            UInt16  frag_off    = 0;
            Byte    flags       = 0;
        };

        struct Ip6Hdr {
            UInt32  src[4]      = { 0, 0, 0, 0 };
            UInt32  dst[4]      = { 0, 0, 0, 0 };
            Byte    proto       = 0;
            UInt16  payload_off = 0;
            UInt16  hdr_len     = 0;
            UInt16  payload_len = 0;
            UInt32  frag_id     = 0;
            UInt16  frag_off    = 0;
            Byte    frag_more   = 0;
        };

        UInt16 Checksum(const void* data, UInt32 len) noexcept;
        UInt16 ChecksumScalar(const void* data, UInt32 len) noexcept;
        bool CpuHasSsse3() noexcept;
        bool CpuHasAvx2() noexcept;
        UInt16 ChecksumDelta(UInt16 old_sum, UInt16 old_word, UInt16 new_word) noexcept;

        bool ParseIp4(const Byte* data, UInt32 len, Ip4Hdr& out) noexcept;
        bool ParseIp6(const Byte* data, UInt32 len, Ip6Hdr& out) noexcept;

        struct IcmpFragNeeded {
            bool     valid = false;
            UInt16   mtu   = 0;
            Byte     family = 4;
            UInt32   src_addr[4] = { 0, 0, 0, 0 };
            UInt16   src_port = 0;
            UInt32   dst_addr[4] = { 0, 0, 0, 0 };
            UInt16   dst_port = 0;
        };

        bool ParseIcmpFragNeeded(const Byte* data, UInt32 len, IcmpFragNeeded& out) noexcept;

        struct FragKey {
            Byte    version  = 0;
            Byte    proto    = 0;
            UInt32  src[4]   = { 0, 0, 0, 0 };
            UInt32  dst[4]   = { 0, 0, 0, 0 };
            UInt32  id       = 0;
            bool operator==(const FragKey& rhs) const noexcept {
                return version == rhs.version && proto == rhs.proto && id == rhs.id &&
                       src[0] == rhs.src[0] && src[1] == rhs.src[1] &&
                       src[2] == rhs.src[2] && src[3] == rhs.src[3] &&
                       dst[0] == rhs.dst[0] && dst[1] == rhs.dst[1] &&
                       dst[2] == rhs.dst[2] && dst[3] == rhs.dst[3];
            }
        };

        struct FragKeyHash {
            size_t operator()(const FragKey& key) const noexcept {
                UInt64 h = static_cast<UInt64>(key.version);
                h = h * 31 + key.proto;
                h = h * 31 + key.id;
                h = h * 31 + key.src[0];
                h = h * 31 + key.src[1];
                h = h * 31 + key.src[2];
                h = h * 31 + key.src[3];
                h = h * 31 + key.dst[0];
                h = h * 31 + key.dst[1];
                h = h * 31 + key.dst[2];
                h = h * 31 + key.dst[3];
                return static_cast<size_t>(h);
            }
        };

        struct Fragment {
            UInt16          offset = 0;
            bool            more   = false;
            const Byte*     data   = NULLPTR;
            UInt32          len    = 0;
        };

        class IpFragTable {
        public:
            IpFragTable(UInt64 timeout_us, UInt32 max_sets) noexcept;
            virtual ~IpFragTable() noexcept;

            Int32 Add(UInt64 now, const FragKey& key, const Fragment& frag, buf::BufRef& out) noexcept;
            UInt32 Expire(UInt64 now) noexcept;
            UInt32 SetCount() const noexcept { return set_count_.load(std::memory_order_relaxed); }
            UInt64 ReassembledCount() const noexcept {
                return reassembled_total_.load(std::memory_order_relaxed);
            }

        private:
            struct FragSet;
            FragSet* FindSet(const FragKey& key) noexcept;
            FragSet* CreateSet(UInt64 now, const FragKey& key) noexcept;
            void DestroySet(FragSet* set) noexcept;

            UInt64  timeout_us_ = 0;
            UInt32  max_sets_   = 0;
            std::atomic<UInt32> set_count_ = 0;
            std::atomic<UInt64> reassembled_total_ = 0;
            std::unordered_map<FragKey, FragSet*, FragKeyHash> sets_;
            std::map<std::array<UInt32, 5>, UInt32> src_counts_;
        };
    }
}

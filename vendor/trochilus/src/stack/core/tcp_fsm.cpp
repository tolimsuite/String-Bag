#include <xtcp/core/tcp.h>
#include <xtcp/core/md5.h>

#if defined(XTCP_X86)
    #if defined(_MSC_VER)
        #include <intrin.h>
        #include <immintrin.h>
    #elif defined(__GNUC__) || defined(__clang__)
        #include <immintrin.h>
    #endif
#endif
#if defined(XTCP_ARM) && defined(__ARM_NEON)
    #include <arm_neon.h>
#endif
#include <xtcp/core/ip.h>
#include <xtcp/cc/cc.h>

#include <chrono>
#include <atomic>
#include <new>

#include <algorithm>
#include <iterator>
#include <cstdlib>
#include <cstring>
#include <utility>

namespace xtcp {
    namespace core {
        namespace {
            constexpr UInt32 kMaxRto = 60 * 1000000;

            inline UInt32 PktCount(UInt32 len, UInt32 mss) noexcept {
                if (0 == mss || len <= mss) {
                    return 1;
                }
                return (len + mss - 1) / mss;
            }







            std::atomic<UInt16> g_ip_id{0};

            inline UInt16 NextIpv4Id() noexcept {
                return static_cast<UInt16>(g_ip_id.fetch_add(1, std::memory_order_relaxed) + 1);
            }

            constexpr Byte kProtoTcp = 6;
            constexpr UInt32 kDefaultWindow = 65535;
            constexpr UInt32 kMaxDataRetries = 15;
            constexpr UInt32 kDelayedAckMs = 40;


            constexpr UInt32 kAdvertisedMss = 1460;




            constexpr UInt32 kPawsMaxIdleMs = 24 * 24 * 3600 * 1000u;
            constexpr UInt32 kOooLimit = 65536;









            inline UInt32 OooCapacity(UInt32 rcv_wnd) noexcept {
                return (rcv_wnd > kOooLimit) ? rcv_wnd : kOooLimit;
            }

            inline UInt16 Load16(const Byte* p) noexcept {
                return static_cast<UInt16>((static_cast<UInt16>(p[0]) << 8) | p[1]);
            }
            inline UInt32 Load32(const Byte* p) noexcept {
                return (static_cast<UInt32>(p[0]) << 24) |
                       (static_cast<UInt32>(p[1]) << 16) |
                       (static_cast<UInt32>(p[2]) << 8)  |
                       static_cast<UInt32>(p[3]);
            }

            inline UInt16 ChecksumCombine(UInt16 a, UInt16 b) noexcept {
                UInt32 sum = (static_cast<UInt32>(~a) & 0xFFFF) + (static_cast<UInt32>(~b) & 0xFFFF);
                sum = (sum & 0xFFFF) + (sum >> 16);
                return static_cast<UInt16>(~sum & 0xFFFF);
            }





            inline UInt32 Byteswap32(UInt32 w) noexcept {
#if defined(__BYTE_ORDER__) && (__BYTE_ORDER__ == __ORDER_BIG_ENDIAN__)
                return w;
#else
                return ((w & 0xFFu) << 24) | ((w & 0xFF00u) << 8) |
                       ((w >> 8) & 0xFF00u) | ((w >> 24) & 0xFFu);
#endif
            }
            inline UInt16 Byteswap16(UInt16 w) noexcept {
#if defined(__BYTE_ORDER__) && (__BYTE_ORDER__ == __ORDER_BIG_ENDIAN__)
                return w;
#else
                return static_cast<UInt16>((w >> 8) | (w << 8));
#endif
            }

#if defined(XTCP_HAS_SSSE3_CODE)
            XTCP_TARGET_SSSE3 inline UInt16 CopyAndChecksumSimd(Byte* dst, const Byte* src, UInt32 len) noexcept {
                __m128i acc_lo = _mm_setzero_si128();
                __m128i acc_hi = _mm_setzero_si128();
                static const __m128i kRev16 = _mm_set_epi8(0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15);
                UInt64 sum = 0;
                UInt32 n = len;
                while (32 <= n) {
                    __m128i x = _mm_loadu_si128(reinterpret_cast<const __m128i*>(src));
                    __m128i y = _mm_loadu_si128(reinterpret_cast<const __m128i*>(src + 16));
                    _mm_storeu_si128(reinterpret_cast<__m128i*>(dst), x);
                    _mm_storeu_si128(reinterpret_cast<__m128i*>(dst + 16), y);
                    x = _mm_shuffle_epi8(x, kRev16);
                    y = _mm_shuffle_epi8(y, kRev16);
                    acc_lo = _mm_add_epi32(acc_lo, _mm_unpacklo_epi16(x, _mm_setzero_si128()));
                    acc_lo = _mm_add_epi32(acc_lo, _mm_unpackhi_epi16(x, _mm_setzero_si128()));
                    acc_hi = _mm_add_epi32(acc_hi, _mm_unpacklo_epi16(y, _mm_setzero_si128()));
                    acc_hi = _mm_add_epi32(acc_hi, _mm_unpackhi_epi16(y, _mm_setzero_si128()));
                    src += 32;
                    dst += 32;
                    n -= 32;
                    if (0 == (n & 0x3FFF)) {
                        alignas(16) UInt32 lo[4];
                        alignas(16) UInt32 hi[4];
                        _mm_storeu_si128(reinterpret_cast<__m128i*>(lo), acc_lo);
                        _mm_storeu_si128(reinterpret_cast<__m128i*>(hi), acc_hi);
                        for (UInt32 i = 0; i < 4; ++i) {
                            sum += static_cast<UInt64>(lo[i]) + hi[i];
                        }
                        acc_lo = _mm_setzero_si128();
                        acc_hi = _mm_setzero_si128();
                    }
                }
                alignas(16) UInt32 lo[4];
                alignas(16) UInt32 hi[4];
                _mm_storeu_si128(reinterpret_cast<__m128i*>(lo), acc_lo);
                _mm_storeu_si128(reinterpret_cast<__m128i*>(hi), acc_hi);
                for (UInt32 i = 0; i < 4; ++i) {
                    sum += static_cast<UInt64>(lo[i]) + hi[i];
                }
                while (4 <= n) {
                    UInt32 w;
                    std::memcpy(&w, src, 4);
                    sum += Byteswap32(w);
                    std::memcpy(dst, &w, 4);
                    src += 4;
                    dst += 4;
                    n -= 4;
                }
                while (1 < n) {
                    UInt16 w;
                    std::memcpy(&w, src, 2);
                    sum += Byteswap16(w);
                    std::memcpy(dst, &w, 2);
                    src += 2;
                    dst += 2;
                    n -= 2;
                }
                if (0 < n) {
                    dst[0] = src[0];
                    sum += static_cast<UInt16>(static_cast<UInt16>(src[0]) << 8);
                }
                while (0 != (sum >> 16)) {
                    sum = (sum & 0xFFFF) + (sum >> 16);
                }
                return static_cast<UInt16>(~sum & 0xFFFF);
            }
#endif

#if defined(XTCP_HAS_AVX2_CODE)
            XTCP_TARGET_AVX2 inline UInt16 CopyAndChecksumAvx2(Byte* dst, const Byte* src, UInt32 len) noexcept {
                const __m128i rev128 = _mm_set_epi8(0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15);
                const __m256i rev = _mm256_broadcastsi128_si256(rev128);
                const __m256i zero = _mm256_setzero_si256();
                __m256i acc0 = _mm256_setzero_si256();
                __m256i acc1 = _mm256_setzero_si256();
                UInt64 sum = 0;
                UInt32 n = len;
                while (64 <= n) {
                    __m256i x = _mm256_loadu_si256(reinterpret_cast<const __m256i*>(src));
                    __m256i y = _mm256_loadu_si256(reinterpret_cast<const __m256i*>(src + 32));
                    _mm256_storeu_si256(reinterpret_cast<__m256i*>(dst), x);
                    _mm256_storeu_si256(reinterpret_cast<__m256i*>(dst + 32), y);
                    x = _mm256_shuffle_epi8(x, rev);
                    y = _mm256_shuffle_epi8(y, rev);
                    acc0 = _mm256_add_epi32(acc0, _mm256_unpacklo_epi16(x, zero));
                    acc0 = _mm256_add_epi32(acc0, _mm256_unpackhi_epi16(x, zero));
                    acc1 = _mm256_add_epi32(acc1, _mm256_unpacklo_epi16(y, zero));
                    acc1 = _mm256_add_epi32(acc1, _mm256_unpackhi_epi16(y, zero));
                    src += 64;
                    dst += 64;
                    n -= 64;
                    if (0 == (n & 0x3FFF)) {
                        alignas(32) UInt32 lanes[8];
                        _mm256_store_si256(reinterpret_cast<__m256i*>(lanes), acc0);
                        for (UInt32 i = 0; i < 8; ++i) {
                            sum += lanes[i];
                        }
                        _mm256_store_si256(reinterpret_cast<__m256i*>(lanes), acc1);
                        for (UInt32 i = 0; i < 8; ++i) {
                            sum += lanes[i];
                        }
                        acc0 = _mm256_setzero_si256();
                        acc1 = _mm256_setzero_si256();
                    }
                }
                alignas(32) UInt32 lanes_end[8];
                _mm256_store_si256(reinterpret_cast<__m256i*>(lanes_end), acc0);
                for (UInt32 i = 0; i < 8; ++i) {
                    sum += lanes_end[i];
                }
                _mm256_store_si256(reinterpret_cast<__m256i*>(lanes_end), acc1);
                for (UInt32 i = 0; i < 8; ++i) {
                    sum += lanes_end[i];
                }
                while (4 <= n) {
                    UInt32 w;
                    std::memcpy(&w, src, 4);
                    sum += Byteswap32(w);
                    std::memcpy(dst, &w, 4);
                    src += 4;
                    dst += 4;
                    n -= 4;
                }
                while (1 < n) {
                    UInt16 w;
                    std::memcpy(&w, src, 2);
                    sum += Byteswap16(w);
                    std::memcpy(dst, &w, 2);
                    src += 2;
                    dst += 2;
                    n -= 2;
                }
                if (0 < n) {
                    dst[0] = src[0];
                    sum += static_cast<UInt16>(static_cast<UInt16>(src[0]) << 8);
                }
                while (0 != (sum >> 16)) {
                    sum = (sum & 0xFFFF) + (sum >> 16);
                }
                return static_cast<UInt16>(~sum & 0xFFFF);
            }
#endif


#if defined(XTCP_ARM) && defined(__ARM_NEON)
            inline UInt16 CopyAndChecksumNeon(Byte* dst, const Byte* src, UInt32 len) noexcept {
                uint32x4_t acc_lo = vdupq_n_u32(0);
                uint32x4_t acc_hi = vdupq_n_u32(0);
                UInt64 sum = 0;
                UInt32 n = len;
                while (32 <= n) {
                    uint8x16_t x = vld1q_u8(src);
                    uint8x16_t y = vld1q_u8(src + 16);
                    vst1q_u8(dst, x);
                    vst1q_u8(dst + 16, y);

                    x = vrev16q_u8(x);
                    y = vrev16q_u8(y);



                    acc_lo = vaddq_u32(acc_lo, vmovl_u16(vget_low_u16(vreinterpretq_u16_u8(x))));
                    acc_lo = vaddq_u32(acc_lo, vmovl_u16(vget_high_u16(vreinterpretq_u16_u8(x))));
                    acc_hi = vaddq_u32(acc_hi, vmovl_u16(vget_low_u16(vreinterpretq_u16_u8(y))));
                    acc_hi = vaddq_u32(acc_hi, vmovl_u16(vget_high_u16(vreinterpretq_u16_u8(y))));
                    src += 32;
                    dst += 32;
                    n -= 32;
                    if (0 == (n & 0x3FFF)) {
                        alignas(16) UInt32 lo[4];
                        alignas(16) UInt32 hi[4];
                        vst1q_u32(lo, acc_lo);
                        vst1q_u32(hi, acc_hi);
                        for (UInt32 i = 0; i < 4; ++i) {
                            sum += static_cast<UInt64>(lo[i]) + hi[i];
                        }
                        acc_lo = vdupq_n_u32(0);
                        acc_hi = vdupq_n_u32(0);
                    }
                }
                alignas(16) UInt32 lo[4];
                alignas(16) UInt32 hi[4];
                vst1q_u32(lo, acc_lo);
                vst1q_u32(hi, acc_hi);
                for (UInt32 i = 0; i < 4; ++i) {
                    sum += static_cast<UInt64>(lo[i]) + hi[i];
                }
                while (4 <= n) {
                    UInt32 w;
                    std::memcpy(&w, src, 4);
                    sum += Byteswap32(w);
                    std::memcpy(dst, &w, 4);
                    src += 4;
                    dst += 4;
                    n -= 4;
                }
                while (1 < n) {
                    UInt16 w;
                    std::memcpy(&w, src, 2);
                    sum += Byteswap16(w);
                    std::memcpy(dst, &w, 2);
                    src += 2;
                    dst += 2;
                    n -= 2;
                }
                if (0 < n) {
                    dst[0] = src[0];
                    sum += static_cast<UInt16>(static_cast<UInt16>(src[0]) << 8);
                }
                while (0 != (sum >> 16)) {
                    sum = (sum & 0xFFFF) + (sum >> 16);
                }
                return static_cast<UInt16>(~sum & 0xFFFF);
            }
#endif

            inline UInt16 CopyAndChecksum(Byte* dst, const Byte* src, UInt32 len, Md5Ctx* md5 = NULLPTR) noexcept {
#if defined(XTCP_HAS_AVX2_CODE)



                if (NULLPTR == md5 && CpuHasAvx2()) {
                    return CopyAndChecksumAvx2(dst, src, len);
                }
#endif
#if defined(XTCP_HAS_SSSE3_CODE)


                if (NULLPTR == md5 && CpuHasSsse3()) {
                    return CopyAndChecksumSimd(dst, src, len);
                }
#elif defined(XTCP_ARM) && defined(__ARM_NEON)


                if (NULLPTR == md5) {
                    return CopyAndChecksumNeon(dst, src, len);
                }
#else
                (void)md5;
#endif
                UInt64 sum = 0;
                UInt32 n = len;
                while (4 <= n) {
                    UInt32 w;
                    std::memcpy(&w, src, 4);
                    sum += Byteswap32(w);
                    std::memcpy(dst, &w, 4);
                    if (NULLPTR != md5) {
                        Md5Update(*md5, src, 4);
                    }
                    src += 4;
                    dst += 4;
                    n -= 4;
                }
                while (1 < n) {
                    UInt16 w;
                    std::memcpy(&w, src, 2);
                    sum += Byteswap16(w);
                    std::memcpy(dst, &w, 2);
                    if (NULLPTR != md5) {
                        Md5Update(*md5, src, 2);
                    }
                    src += 2;
                    dst += 2;
                    n -= 2;
                }
                if (0 < n) {
                    dst[0] = src[0];
                    sum += static_cast<UInt16>(static_cast<UInt16>(src[0]) << 8);
                    if (NULLPTR != md5) {
                        Md5Update(*md5, src, 1);
                    }
                }
                while (0 != (sum >> 16)) {
                    sum = (sum & 0xFFFF) + (sum >> 16);
                }
                return static_cast<UInt16>(~sum & 0xFFFF);
            }

            buf::BufRef BuildSegmentPacket(const Endpoint& local, const Endpoint& remote, UInt32 seq, UInt32 ack,
                                           UInt16 flags, const Byte* payload, UInt32 payload_len,
                                           UInt16 window, Byte wscale = 0,
                                           const Byte* md5_key = NULLPTR, UInt32 md5_key_len = 0,
                                           const UInt32* sack_blocks = NULLPTR, Byte sack_blocks_count = 0,
                                           const Byte* tfo_cookie = NULLPTR,
                                           bool mark_ect = false,
                                           bool include_ts = false, UInt32 ts_val = 0, UInt32 ts_ecr = 0,
                                           bool no_sack_permitted = false) noexcept {
                const bool is_v6 = (6 == remote.family);




                const bool include_wscale = (0 != (flags & kFlagSyn));
                const bool include_mss = (0 != (flags & kFlagSyn));



                const bool include_sack = (0 != (flags & kFlagSyn)) && !no_sack_permitted;
                const bool include_md5 = (NULLPTR != md5_key && 0 < md5_key_len);
                const bool include_tfo = (0 != (flags & kFlagSyn)) && (NULLPTR != tfo_cookie) && !include_md5;










                const UInt32 syn_opt_len = (include_mss ? 4 : 0) + (include_sack ? 4 : 0) +
                                           (include_wscale ? 4 : 0) + (include_tfo ? 12 : 0) +
                                           (include_ts ? 12 : 0);

                Byte sack_n = 0;
                UInt32 sack_opt_len = 0;
                if (!include_sack && NULLPTR != sack_blocks && 0 < sack_blocks_count) {








                    const UInt32 used = syn_opt_len + (include_md5 ? 20 : 0);
                    const UInt32 room = (used < 40) ? 40 - used : 0;
                    const UInt32 fit = (room >= 2 + 8) ? (room - 2) / 8 : 0;
                    const Byte sack_cap = static_cast<Byte>(fit < 4 ? fit : 4);
                    sack_n = (sack_blocks_count > sack_cap) ? sack_cap : sack_blocks_count;
                    sack_opt_len = (0 < sack_n) ? (((2 + 8 * sack_n) + 3) & ~3u) : 0;
                }
                const UInt32 md5_off = syn_opt_len + sack_opt_len;
                const UInt32 opt_len = md5_off + (include_md5 ? 20 : 0);
                const UInt32 ip_hdr_len = is_v6 ? 40 : 20;
                const UInt32 tcp_hdr_len = 20 + opt_len;
                const UInt32 total = ip_hdr_len + tcp_hdr_len + payload_len;
                buf::BufRef packet = buf::BufRef::Acquire(total);
                if (packet.IsEmpty()) {
                    return packet;
                }
                Byte* p = packet.Data();

                if (is_v6) {

                    p[0] = 0x60;
                    p[1] = mark_ect ? 0x20 : 0x00;
                    p[2] = 0x00;
                    p[3] = 0x00;
                    p[4] = static_cast<Byte>((tcp_hdr_len + payload_len) >> 8);
                    p[5] = static_cast<Byte>((tcp_hdr_len + payload_len) & 0xFF);
                    p[6] = kProtoTcp;
                    p[7] = 64;
                    for (UInt32 i = 0; i < 4; ++i) {
                        const UInt32 src = local.addr[i];
                        const UInt32 dst = remote.addr[i];
                        Byte* sp = p + 8 + i * 4;
                        Byte* dp = p + 24 + i * 4;
                        sp[0] = static_cast<Byte>(src >> 24);
                        sp[1] = static_cast<Byte>(src >> 16);
                        sp[2] = static_cast<Byte>(src >> 8);
                        sp[3] = static_cast<Byte>(src & 0xFF);
                        dp[0] = static_cast<Byte>(dst >> 24);
                        dp[1] = static_cast<Byte>(dst >> 16);
                        dp[2] = static_cast<Byte>(dst >> 8);
                        dp[3] = static_cast<Byte>(dst & 0xFF);
                    }
                } else {

                    p[0] = 0x45;
                    p[1] = mark_ect ? 0x02 : 0x00;
                    p[2] = static_cast<Byte>(total >> 8);
                    p[3] = static_cast<Byte>(total & 0xFF);
                    const UInt16 ip_id = NextIpv4Id();
                    p[4] = static_cast<Byte>(ip_id >> 8);
                    p[5] = static_cast<Byte>(ip_id & 0xFF);
                    p[6] = 0x40;
                    p[7] = 0x00;
                    p[8] = 64;
                    p[9] = kProtoTcp;
                    p[10] = 0x00;
                    p[11] = 0x00;
                    p[12] = static_cast<Byte>(local.addr[0] >> 24);
                    p[13] = static_cast<Byte>(local.addr[0] >> 16);
                    p[14] = static_cast<Byte>(local.addr[0] >> 8);
                    p[15] = static_cast<Byte>(local.addr[0] & 0xFF);
                    p[16] = static_cast<Byte>(remote.addr[0] >> 24);
                    p[17] = static_cast<Byte>(remote.addr[0] >> 16);
                    p[18] = static_cast<Byte>(remote.addr[0] >> 8);
                    p[19] = static_cast<Byte>(remote.addr[0] & 0xFF);
                    const UInt16 ip_sum = Checksum(p, 20);
                    p[10] = static_cast<Byte>(ip_sum >> 8);
                    p[11] = static_cast<Byte>(ip_sum & 0xFF);
                }


                Byte* t = p + ip_hdr_len;
                t[0] = static_cast<Byte>(local.port >> 8);
                t[1] = static_cast<Byte>(local.port & 0xFF);
                t[2] = static_cast<Byte>(remote.port >> 8);
                t[3] = static_cast<Byte>(remote.port & 0xFF);
                t[4] = static_cast<Byte>(seq >> 24);
                t[5] = static_cast<Byte>(seq >> 16);
                t[6] = static_cast<Byte>(seq >> 8);
                t[7] = static_cast<Byte>(seq & 0xFF);
                t[8] = static_cast<Byte>(ack >> 24);
                t[9] = static_cast<Byte>(ack >> 16);
                t[10] = static_cast<Byte>(ack >> 8);
                t[11] = static_cast<Byte>(ack & 0xFF);

                t[12] = static_cast<Byte>(((20 + opt_len) >> 2) << 4);
                t[13] = static_cast<Byte>(((flags & kFlagFin) ? 0x01 : 0x00) |
                                         ((flags & kFlagSyn) ? 0x02 : 0x00) |
                                         ((flags & kFlagRst) ? 0x04 : 0x00) |
                                         ((flags & kFlagPsh) ? 0x08 : 0x00) |
                                         ((flags & kFlagAck) ? 0x10 : 0x00) |
                                         ((flags & kFlagUrg) ? 0x20 : 0x00) |
                                         ((flags & kFlagEce) ? 0x40 : 0x00) |
                                         ((flags & kFlagCwr) ? 0x80 : 0x00));
                t[14] = static_cast<Byte>(window >> 8);
                t[15] = static_cast<Byte>(window & 0xFF);
                t[16] = 0x00;
                t[17] = 0x00;
                t[18] = 0x00;
                t[19] = 0x00;
                if (include_mss) {
                    t[20] = 2;
                    t[21] = 4;
                    t[22] = 0x05;
                    t[23] = 0xB4;
                }
                if (include_sack) {
                    t[24] = 4;
                    t[25] = 2;
                    t[26] = 1;
                    t[27] = 1;
                }
                if (include_wscale) {
                    t[28] = 3;
                    t[29] = 3;
                    t[30] = wscale;
                    t[31] = 1;
                }


                if (include_tfo) {
                    t[32] = 34;
                    t[33] = 10;
                    for (UInt32 i = 0; i < 8; ++i) {
                        t[34 + i] = tfo_cookie[i];
                    }
                    t[42] = 1;
                    t[43] = 1;
                }





                if (include_ts) {
                    const UInt32 ts_off = 20 + syn_opt_len - 12;
                    t[ts_off]     = 8;
                    t[ts_off + 1] = 10;
                    t[ts_off + 2] = static_cast<Byte>(ts_val >> 24);
                    t[ts_off + 3] = static_cast<Byte>(ts_val >> 16);
                    t[ts_off + 4] = static_cast<Byte>(ts_val >> 8);
                    t[ts_off + 5] = static_cast<Byte>(ts_val & 0xFF);
                    t[ts_off + 6] = static_cast<Byte>(ts_ecr >> 24);
                    t[ts_off + 7] = static_cast<Byte>(ts_ecr >> 16);
                    t[ts_off + 8] = static_cast<Byte>(ts_ecr >> 8);
                    t[ts_off + 9] = static_cast<Byte>(ts_ecr & 0xFF);
                    t[ts_off + 10] = 1;
                    t[ts_off + 11] = 1;
                }

                if (0 < sack_n) {
                    Byte* so = t + 20 + syn_opt_len;
                    so[0] = 5;
                    so[1] = static_cast<Byte>(2 + 8 * sack_n);
                    for (Byte b = 0; b < sack_n; ++b) {
                        const UInt32 left = sack_blocks[b * 2];
                        const UInt32 right = sack_blocks[b * 2 + 1];
                        so[2 + b * 8]     = static_cast<Byte>(left >> 24);
                        so[3 + b * 8]     = static_cast<Byte>(left >> 16);
                        so[4 + b * 8]     = static_cast<Byte>(left >> 8);
                        so[5 + b * 8]     = static_cast<Byte>(left & 0xFF);
                        so[6 + b * 8]     = static_cast<Byte>(right >> 24);
                        so[7 + b * 8]     = static_cast<Byte>(right >> 16);
                        so[8 + b * 8]     = static_cast<Byte>(right >> 8);
                        so[9 + b * 8]     = static_cast<Byte>(right & 0xFF);
                    }
                    for (UInt32 pad = 2 + 8 * sack_n; pad < sack_opt_len; ++pad) {
                        so[pad] = 1;
                    }
                }
                if (include_md5) {


                    t[20 + md5_off]     = 19;
                    t[21 + md5_off]     = 18;
                    for (UInt32 i = 0; i < 16; ++i) {
                        t[22 + md5_off + i] = 0;
                    }
                    t[38 + md5_off]     = 1;
                    t[39 + md5_off]     = 1;
                }






                Byte pseudo[40];
                UInt32 pseudo_len = 0;
                if (is_v6) {
                    for (UInt32 i = 0; i < 4; ++i) {
                        const UInt32 src = local.addr[i];
                        const UInt32 dst = remote.addr[i];
                        Byte* sp = pseudo + i * 4;
                        Byte* dp = pseudo + 16 + i * 4;
                        sp[0] = static_cast<Byte>(src >> 24);
                        sp[1] = static_cast<Byte>(src >> 16);
                        sp[2] = static_cast<Byte>(src >> 8);
                        sp[3] = static_cast<Byte>(src & 0xFF);
                        dp[0] = static_cast<Byte>(dst >> 24);
                        dp[1] = static_cast<Byte>(dst >> 16);
                        dp[2] = static_cast<Byte>(dst >> 8);
                        dp[3] = static_cast<Byte>(dst & 0xFF);
                    }
                    pseudo[32] = static_cast<Byte>((tcp_hdr_len + payload_len) >> 24);
                    pseudo[33] = static_cast<Byte>((tcp_hdr_len + payload_len) >> 16);
                    pseudo[34] = static_cast<Byte>((tcp_hdr_len + payload_len) >> 8);
                    pseudo[35] = static_cast<Byte>((tcp_hdr_len + payload_len) & 0xFF);
                    pseudo[36] = 0x00;
                    pseudo[37] = 0x00;
                    pseudo[38] = 0x00;
                    pseudo[39] = kProtoTcp;
                    pseudo_len = 40;
                } else {
                    pseudo[0] = static_cast<Byte>(local.addr[0] >> 24);
                    pseudo[1] = static_cast<Byte>(local.addr[0] >> 16);
                    pseudo[2] = static_cast<Byte>(local.addr[0] >> 8);
                    pseudo[3] = static_cast<Byte>(local.addr[0] & 0xFF);
                    pseudo[4] = static_cast<Byte>(remote.addr[0] >> 24);
                    pseudo[5] = static_cast<Byte>(remote.addr[0] >> 16);
                    pseudo[6] = static_cast<Byte>(remote.addr[0] >> 8);
                    pseudo[7] = static_cast<Byte>(remote.addr[0] & 0xFF);
                    pseudo[8] = 0x00;
                    pseudo[9] = kProtoTcp;
                    pseudo[10] = static_cast<Byte>((tcp_hdr_len + payload_len) >> 8);
                    pseudo[11] = static_cast<Byte>((tcp_hdr_len + payload_len) & 0xFF);
                    pseudo_len = 12;
                }







                Md5Ctx md5_ctx;
                if (include_md5) {
                    Md5Init(md5_ctx);
                    Md5Update(md5_ctx, pseudo, pseudo_len);
                    Md5Update(md5_ctx, t, tcp_hdr_len);
                }


                UInt16 payload_sum = 0;
                if (0 < payload_len) {
                    payload_sum = CopyAndChecksum(t + 20 + opt_len, payload, payload_len,
                                                  include_md5 ? &md5_ctx : NULLPTR);
                }
                if (include_md5) {
                    Md5Update(md5_ctx, md5_key, md5_key_len);
                    std::uint8_t digest[16];
                    Md5Final(md5_ctx, digest);
                    for (UInt32 i = 0; i < 16; ++i) {
                        t[20 + md5_off + 2 + i] = static_cast<Byte>(digest[i]);
                    }
                }



                const UInt16 pseudo_sum = Checksum(pseudo, pseudo_len);
                const UInt16 tcp_sum = Checksum(t, tcp_hdr_len);
                const UInt16 sum = ChecksumCombine(ChecksumCombine(pseudo_sum, tcp_sum), payload_sum);
                t[16] = static_cast<Byte>(sum >> 8);
                t[17] = static_cast<Byte>(sum & 0xFF);

                packet.SetLen(total);
                packet.Meta().mss = 0;
                packet.Meta().segs = 0;
                return packet;
            }

            void SendSegmentPacket(const Endpoint& local, const Endpoint& remote, UInt32 seq, UInt32 ack,
                                   UInt16 flags, const Byte* payload, UInt32 payload_len,
                                   UInt16 window, const TxSink& sink, Byte wscale = 0,
                                   const Byte* md5_key = NULLPTR, UInt32 md5_key_len = 0,
                                   const UInt32* sack_blocks = NULLPTR, Byte sack_blocks_count = 0,
                                   const Byte* tfo_cookie = NULLPTR,
                                   bool mark_ect = false,
                                   bool include_ts = false, UInt32 ts_val = 0, UInt32 ts_ecr = 0,
                                   bool no_sack_permitted = false) noexcept {
                buf::BufRef packet = BuildSegmentPacket(local, remote, seq, ack, flags, payload, payload_len, window, wscale, md5_key, md5_key_len, sack_blocks, sack_blocks_count, tfo_cookie, mark_ect, include_ts, ts_val, ts_ecr, no_sack_permitted);
                if (!packet.IsEmpty() && sink) {
                    sink(std::move(packet));
                }
            }
        }

        bool ParseTcp(const Byte* data, UInt32 len, TcpHdr& out) noexcept {
            if (NULLPTR == data || 20 > len) {
                return false;
            }
            const UInt16 off_field = static_cast<UInt16>(data[12] >> 4);
            const UInt32 hdr_len = static_cast<UInt32>(off_field) * 4;
            if (20 > hdr_len || hdr_len > len) {
                return false;
            }
            out.sport = Load16(data + 0);
            out.dport = Load16(data + 2);
            out.seq = Load32(data + 4);
            out.ack = Load32(data + 8);
            out.flags = static_cast<UInt16>(
                ((data[13] & 0x01) ? kFlagFin : 0) |
                ((data[13] & 0x02) ? kFlagSyn : 0) |
                ((data[13] & 0x04) ? kFlagRst : 0) |
                ((data[13] & 0x08) ? kFlagPsh : 0) |
                ((data[13] & 0x10) ? kFlagAck : 0) |
                ((data[13] & 0x20) ? kFlagUrg : 0) |
                ((data[13] & 0x40) ? kFlagEce : 0) |
                ((data[13] & 0x80) ? kFlagCwr : 0));
            out.window = Load16(data + 14);
            out.checksum = Load16(data + 16);
            out.urgent = Load16(data + 18);
            out.hdr_len = static_cast<Byte>(hdr_len);
            out.payload_off = static_cast<UInt16>(hdr_len);
            return true;
        }

        bool ParseTcpOpts(const Byte* data, UInt32 len, UInt32 hdr_len, TcpOpts& out) noexcept {
            if (NULLPTR == data || len < hdr_len || hdr_len < 20) {
                return false;
            }
            UInt32 off = 20;
            const UInt32 end = hdr_len;
            while (off < end) {
                const Byte kind = data[off];
                if (0 == kind) {
                    break;
                }
                if (1 == kind) {
                    ++off;
                    continue;
                }
                if ((off + 1) >= end) {
                    return false;
                }
                const Byte opt_len = data[off + 1];
                if (opt_len < 2 || (off + opt_len) > end) {
                    return false;
                }
                switch (kind) {
                case 2:
                    if (4 == opt_len) {
                        out.has_mss = true;
                        out.mss = static_cast<UInt16>((static_cast<UInt16>(data[off + 2]) << 8) | data[off + 3]);
                    }
                    break;
                case 3:
                    if (3 == opt_len) {
                        out.has_wscale = true;
                        out.wscale = data[off + 2];
                        if (14 < out.wscale) {
                            out.wscale = 14;
                        }
                    }
                    break;
                case 4:
                    if (2 == opt_len) {
                        out.has_sack = true;
                    }
                    break;
                case 5: {
                    const UInt32 n = (opt_len - 2) / 8;
                    if (1 <= n && n <= 4 && (off + opt_len) <= end) {
                        out.has_sack = true;
                        out.sack_count = static_cast<Byte>(n);
                        for (UInt32 b = 0; b < n; ++b) {
                            out.sack[b][0] = Load32(data + off + 2 + b * 8);
                            out.sack[b][1] = Load32(data + off + 6 + b * 8);
                        }








                        for (UInt32 a = 1; a < n; ++a) {
                            const UInt32 key_l = out.sack[a][0];
                            const UInt32 key_r = out.sack[a][1];
                            UInt32 j = a;
                            while (0 < j && SeqLt(key_l, out.sack[j - 1][0])) {
                                out.sack[j][0] = out.sack[j - 1][0];
                                out.sack[j][1] = out.sack[j - 1][1];
                                --j;
                            }
                            out.sack[j][0] = key_l;
                            out.sack[j][1] = key_r;
                        }
                    }
                    break;
                }
                case 8:
                    if (10 == opt_len) {
                        out.has_timestamp = true;
                        out.ts_val = Load32(data + off + 2);
                        out.ts_ecr = Load32(data + off + 6);
                    }
                    break;
                case 34: {





                    if (2 + kTfoMinCookieLen <= opt_len && opt_len <= 2 + kTfoMaxCookieLen) {
                        out.has_tfo = true;
                        const UInt32 n = static_cast<UInt32>(opt_len - 2) < kTfoCookieLen
                                             ? static_cast<UInt32>(opt_len - 2)
                                             : kTfoCookieLen;
                        for (UInt32 i = 0; i < n; ++i) {
                            out.tfo_cookie[i] = data[off + 2 + i];
                        }
                    }
                    break;
                }
                default:
                    break;
                }
                off += opt_len;
            }
            return true;
        }

        TimePoint TcpConn::NowUs() noexcept {
            return static_cast<TimePoint>(
                std::chrono::duration_cast<std::chrono::microseconds>(
                    std::chrono::steady_clock::now().time_since_epoch()).count());
        }

        void TcpConn::MaybeMarkAppLimited(UInt32 inflight, TimePoint now) noexcept {








            const UInt32 cwnd_pkts = cc_.snd_cwnd;
            const UInt32 inflight_pkts = (0 < peer_mss_)
                ? ((inflight + peer_mss_ - 1) / peer_mss_) : inflight;



            const bool tx_idle = pending_send_.empty() &&
                                 (0 == pacing_deadline_ || now >= pacing_deadline_);
            if (cc::IsAppLimited(static_cast<UInt32>(pending_send_.size()), tx_idle,
                                 inflight_pkts, cwnd_pkts,
                                 lost_out_pkts_, retrans_out_pkts_, peer_mss_)) {


                const UInt64 marker = cc_.delivered_pkts + inflight_pkts;
                cc_.app_limited = (0 != marker) ? static_cast<UInt32>(marker) : 1u;
            }
        }

        void TcpConn::MarkPoolLimited(UInt32 inflight) noexcept {


            if (0 != inflight && !tx_waiter_.IsWaiting()) return;



            const UInt32 packets = peer_mss_ > 0
                ? (inflight + peer_mss_ - 1) / peer_mss_ : inflight;
            const UInt32 marker = static_cast<UInt32>(cc_.delivered_pkts + packets);
            cc_.app_limited = (0 != marker) ? marker : 1u;
        }

        void TcpConn::ClearAppLimitedMarker() noexcept {






            if (0 != cc_.app_limited &&
                static_cast<Int32>(static_cast<UInt32>(cc_.delivered_pkts) - cc_.app_limited) > 0) {
                cc_.app_limited = 0;
            }
        }

        UInt32 TcpConn::PacingEdtUs(TimePoint now) const noexcept {








            return (pacing_deadline_ > now)
                ? static_cast<UInt32>(pacing_deadline_ - now)
                : 0;
        }

        void TcpConn::NotifyTxStart(bool pipe_empty) noexcept {
            if (!pipe_empty || NULLPTR == cc_ops_ || NULLPTR == cc_ops_->cwnd_event) {
                return;
            }
            const UInt64 old_rate = cc_.pacing_rate;
            cc_ops_->cwnd_event(&cc_, cc::kCaEventTxStart);
            if (cc_.pacing_rate != old_rate) {
                pacing_deadline_ = 0;
            }
        }

        TcpConn::TcpConn(TcpState state, const Endpoint& local, const Endpoint& remote, UInt32 iss, UInt32 irs, TxSink sink) noexcept
            : state_(state), local_(local), remote_(remote), iss_(iss), irs_(irs), sink_(std::move(sink)) {
            snd_una_ = iss_ + 1;
            snd_nxt_ = iss_ + 1;
            rcv_nxt_ = irs_ + 1;
            window_ = kDefaultWindow;
            rcv_wnd_ = kDefaultWindow;
            snd_wnd_ = kDefaultWindow;


            max_window_ = kDefaultWindow;


            cc_.snd_cwnd = 10;
            cc_.snd_ssthresh = 0x7FFFFFFF;
            cc_.mss = peer_mss_;
            cc_.rcv_wnd = rcv_wnd_;
            cc_.snd_wnd = snd_wnd_;
        }

        TcpConn::~TcpConn() noexcept {
            std::lock_guard<std::recursive_mutex> scope(syncobj_);
            if (NULLPTR != cc_ops_ && NULLPTR != cc_ops_->release) {
                cc_ops_->release(&cc_);
            }
        }

        bool TcpConn::SetCongestionControl(const char* name) noexcept {
            std::lock_guard<std::recursive_mutex> scope(syncobj_);
            if (NULLPTR != cc_ops_ && NULLPTR != cc_ops_->release) {
                cc_ops_->release(&cc_);
                cc_ops_ = NULLPTR;
            }
            if (NULLPTR == name || 0 == name[0] || 0 == std::strcmp(name, "reno")) {
                return true;
            }
            cc::XtcpCongestionOps copy;
            if (!cc::GetCongestionControl(name, copy)) {
                return false;
            }




            cc_ops_owner_ = std::make_unique<cc::XtcpCongestionOps>(copy);
            cc_ops_ = cc_ops_owner_.get();
            if (NULLPTR != cc_ops_->init) {
                cc_ops_->init(&cc_);
            }
            return true;
        }

        void TcpConn::Transition(TcpState next) noexcept {
            state_ = next;


            if (TcpState::kClosed == next || TcpState::kTimeWait == next) {
                tx_waiter_.Cancel();
                timers_dirty_.store(true, std::memory_order_relaxed);
            }





            if (TcpState::kClosed == next) {
                rto_deadline_ = 0;
                persist_deadline_ = 0;
                retrans_queue_.clear();

                pipe_sacked_bytes_ = 0;
                pipe_lost_bytes_ = 0;
                pipe_retrans_bytes_ = 0;
                ack_pending_ = false;
                ack_count_ = 0;
                ack_deadline_ = 0;
                close_pending_ = false;
            }
        }

        void TcpConn::SendSegment(UInt32 seq, UInt32 ack, UInt16 flags, const Byte* payload, UInt32 payload_len) noexcept {






            UInt16 out_flags = flags;
            if (cwr_pending_ && 0 == (flags & (kFlagSyn | kFlagRst))) {
                out_flags |= kFlagCwr;
                cwr_pending_ = false;
            }

            const UInt16 advertised = AdvertisedWindow();





            UInt32 sack_buf[8];
            Byte sack_n = 0;
            if (0 == (flags & (kFlagSyn | kFlagRst)) && sack_ok_) {




                if (dsack_pending_) {
                    sack_buf[0] = dsack_left_;
                    sack_buf[1] = dsack_right_;
                    dsack_pending_ = false;
                    sack_n = 1;
                }
                if (!ooo_.empty()) {
                    const Byte n2 = BuildSackRanges(sack_buf + 2 * sack_n,
                                                    static_cast<Byte>(4 - sack_n));
                    sack_n = static_cast<Byte>(sack_n + n2);
                }
            }






            const bool include_ts = timestamps_ok_ && 0 == (flags & (kFlagSyn | kFlagRst));
            const UInt32 ts_val = include_ts ? static_cast<UInt32>((NowUs() / 1000) & 0xFFFFFFFF) : 0;
            const UInt32 ts_ecr = include_ts ? ts_recent_ : 0;





            const bool sack_offer = (0 != (flags & kFlagSyn)) &&
                (no_sack_permitted_ || (0 != (flags & kFlagAck) && !peer_syn_sack_));
            SendSegmentPacket(local_, remote_, seq, ack, out_flags, payload, payload_len, advertised, sink_, rcv_wscale_,
                              Md5Key(), Md5KeyLen(), (0 < sack_n) ? sack_buf : NULLPTR, sack_n, NULLPTR, false,
                              include_ts, ts_val, ts_ecr, sack_offer);
        }

        Byte TcpConn::BuildSackRanges(UInt32* out, Byte max_pairs) const noexcept {









            Byte n = 0;
            UInt32 cur_left = 0, cur_right = 0;
            bool have = false;





            bool wrap = false;
            std::pair<UInt32, UInt32> stack_buf[16];
            std::vector<std::pair<UInt32, UInt32>> heap_buf;
            UInt32 seg_count = 0;
            for (const auto& kv : ooo_) {
                if (SeqLt(kv.first, rcv_nxt_)) {


                    continue;
                }
                if (kv.first < rcv_nxt_) {
                    wrap = true;
                }
                if (seg_count < 16) {
                    stack_buf[seg_count++] = { kv.first, static_cast<UInt32>(kv.second.data.size()) };
                } else {
                    if (heap_buf.empty()) {
                        heap_buf.reserve(ooo_.size());
                    }
                    heap_buf.emplace_back(kv.first, static_cast<UInt32>(kv.second.data.size()));
                }
            }
            if (wrap) {



                const UInt32 sn = seg_count < 16 ? seg_count : 16;
                if (heap_buf.empty()) {
                    heap_buf.reserve(ooo_.size());
                }
                for (UInt32 i = 0; i < sn; ++i) {
                    heap_buf.push_back(stack_buf[i]);
                }
                seg_count = 0;
                const auto cmp = [](const std::pair<UInt32, UInt32>& a, const std::pair<UInt32, UInt32>& b) {
                    return SeqLt(a.first, b.first);
                };
                std::sort(heap_buf.begin(), heap_buf.end(), cmp);
            }
            const UInt32 stack_n = seg_count < 16 ? seg_count : 16;
            for (UInt32 i = 0; i < stack_n; ++i) {
                const UInt32 left = stack_buf[i].first;
                const UInt32 right = left + stack_buf[i].second;
                if (!have) {
                    cur_left = left;
                    cur_right = right;
                    have = true;
                    continue;
                }
                if (SeqLe(left, cur_right)) {
                    if (SeqLt(cur_right, right)) {
                        cur_right = right;
                    }
                    continue;
                }
                if (n < max_pairs) {
                    out[n * 2] = cur_left;
                    out[n * 2 + 1] = cur_right;
                    ++n;
                }
                cur_left = left;
                cur_right = right;
            }
            for (const auto& pr : heap_buf) {
                const UInt32 left = pr.first;
                const UInt32 right = left + pr.second;
                if (!have) {
                    cur_left = left;
                    cur_right = right;
                    have = true;
                    continue;
                }
                if (SeqLe(left, cur_right)) {
                    if (SeqLt(cur_right, right)) {
                        cur_right = right;
                    }
                    continue;
                }
                if (n < max_pairs) {
                    out[n * 2] = cur_left;
                    out[n * 2 + 1] = cur_right;
                    ++n;
                }
                cur_left = left;
                cur_right = right;
            }
            if (have && n < max_pairs) {
                out[n * 2] = cur_left;
                out[n * 2 + 1] = cur_right;
                ++n;
            }






            if (1 < n) {
                const UInt32 first_l = out[0];
                const UInt32 first_r = out[1];
                out[0] = out[(n - 1) * 2];
                out[1] = out[(n - 1) * 2 + 1];
                out[(n - 1) * 2] = first_l;
                out[(n - 1) * 2 + 1] = first_r;
            }
            return n;
        }

        void TcpConn::UpdateRto(UInt32 sample_us) noexcept {
            if (0 == srtt_) {

                srtt_ = sample_us;
                rttvar_ = sample_us / 2;
                rto_ = static_cast<UInt32>(static_cast<UInt64>(srtt_) + 4ull * rttvar_);
            } else {



                rttvar_ = static_cast<UInt32>((3ull * rttvar_ + static_cast<UInt64>(std::llabs(static_cast<Int64>(srtt_) - static_cast<Int64>(sample_us)))) / 4);
                srtt_ = static_cast<UInt32>((7ull * srtt_ + sample_us) / 8);
                rto_ = static_cast<UInt32>(static_cast<UInt64>(srtt_) + 4ull * rttvar_);
            }
            if (rto_ > kMaxRto) {
                rto_ = kMaxRto;
            }







            if (rto_ < 200000) {
                rto_ = 200000;
            }
        }

        void TcpConn::ArmRetransmit(TimePoint now, UInt32 interval_us) noexcept {



            rto_deadline_ = now + ((0 == interval_us) ? rto_ : interval_us);
            timers_dirty_.store(true, std::memory_order_relaxed);
        }

        void TcpConn::EmitRateSample(TimePoint now, UInt32 acked, UInt32 rtt_sample,
                                    UInt64 prior_in_flight_bytes, UInt32 ack) noexcept {









            ClearAppLimitedMarker();
            if (0 == last_rate_sample_) {





                last_rate_sample_ = now;
                last_delivered_ = cc_.delivered;
                last_delivered_pkts_ = cc_.delivered_pkts;
                cc::RateSample rs;
                rs.acked = acked;
                rs.delivered = 0;
                rs.rtt_us = rtt_sample;
                rs.lost = 0;
                rs.interval_us = 0;
                rs.is_app_limited = batch_app_limited_;



                rs.prior_delivered = 0;
                rs.delivered_total = cc_.delivered;
                rs.is_ack_delayed = false;
                rs.delivered_pkts = 0;
                rs.prior_delivered_pkts = 0;
                rs.delivered_total_pkts = cc_.delivered_pkts;
                rs.prior_in_flight_bytes = prior_in_flight_bytes;
                rs.pacing_edt_us = PacingEdtUs(now);




                cc_.inflight = PipeInFlightBytes();
                cc::ApplyRateSample(&cc_, cc_ops_, &rs, ack);
            } else {
                const UInt32 interval_us = static_cast<UInt32>(
                    (now > last_rate_sample_) ? (now - last_rate_sample_) : 0);
                if (0 < interval_us) {




                    const UInt64 delivered_delta = cc_.delivered - last_delivered_;
                    const UInt64 delivered_pkts_delta =
                        cc_.delivered_pkts - last_delivered_pkts_;
                    const UInt32 lost_report = (cc_.lost > 0xFFFFFFFFull)
                        ? 0xFFFFFFFFu
                        : static_cast<UInt32>(cc_.lost);
                    const UInt32 lost_pkts_report = cc_.lost_pkts;
                    cc_.lost = 0;
                    cc_.lost_pkts = 0;
                    cc::RateSample rs;
                    rs.acked = acked;
                    rs.delivered = (delivered_delta > 0xFFFFFFFFull)
                        ? 0xFFFFFFFFu
                        : static_cast<UInt32>(delivered_delta);
                    rs.rtt_us = rtt_sample;
                    rs.lost = lost_report;
                    rs.lost_pkts = lost_pkts_report;


                    rs.interval_us = interval_us;
                    rs.is_app_limited = batch_app_limited_;
                    rs.prior_delivered = batch_prior_delivered_;
                    rs.delivered_total = cc_.delivered;
                    rs.is_ack_delayed = last_ack_delayed_;


                    rs.delivered_pkts = (delivered_pkts_delta > 0xFFFFFFFFull)
                        ? 0xFFFFFFFFu
                        : static_cast<UInt32>(delivered_pkts_delta);
                    rs.prior_delivered_pkts = batch_prior_delivered_pkts_;
                    rs.delivered_total_pkts = cc_.delivered_pkts;
                    rs.prior_in_flight_bytes = prior_in_flight_bytes;
                    rs.pacing_edt_us = PacingEdtUs(now);


                    cc_.inflight = PipeInFlightBytes();
                    last_rate_sample_ = now;
                    last_delivered_ = cc_.delivered;
                    last_delivered_pkts_ = cc_.delivered_pkts;
                    cc::ApplyRateSample(&cc_, cc_ops_, &rs, ack);


                    batch_prior_delivered_ = 0;
                    batch_prior_delivered_pkts_ = 0;
                    batch_app_limited_ = 0;
                    batch_retrans_ = false;
                    last_ack_delayed_ = false;
                }



            }
        }

        void TcpConn::RetransmitFront(TimePoint now, bool fresh_ts) noexcept {
            if (retrans_queue_.empty()) {
                rto_deadline_ = 0;
                return;
            }
            SentSeg& seg = retrans_queue_.front();



            if (kMaxDataRetries <= seg.retries) {
                Transition(TcpState::kClosed);
                NotifyStateChanged();
                timers_dirty_.store(true, std::memory_order_relaxed);
                rto_deadline_ = 0;
                return;
            }







            if (0 == snd_wnd_) {









                if (TcpState::kFinWait1 == state_ || TcpState::kLastAck == state_ ||
                    TcpState::kClosing == state_) {



                    ++seg.retries;
                }
                rto_deadline_ = now + ((0 == seg.rto) ? rto_ : seg.rto);
                timers_dirty_.store(true, std::memory_order_relaxed);
                return;
            }
            const UInt32 tx_len = (seg.len < snd_wnd_) ? seg.len : snd_wnd_;
            buf::BufRef copy;
            if (seg.len == tx_len) {
                if (fresh_ts && timestamps_ok_ && !Md5Enabled()) {












                    const buf::BufRef& orig = seg.data;
                    if (!orig.IsEmpty()) {
                        const UInt32 ip_hdr_len = (6 == remote_.family) ? 40 : 20;
                        const UInt32 tcp_hdr_len =
                            static_cast<UInt32>(orig.Data()[ip_hdr_len + 12] >> 4) * 4;





                        const Byte orig_flags = orig.Data()[ip_hdr_len + 13];
                        const UInt16 retx_flags =
                            static_cast<UInt16>(kFlagAck | (orig_flags & (kFlagPsh | kFlagUrg)));
                        copy = BuildSegmentPacket(local_, remote_, seg.seq, rcv_nxt_,
                                                  retx_flags,
                                                  orig.Data() + ip_hdr_len + tcp_hdr_len, tx_len,
                                                  AdvertisedWindow(), rcv_wscale_,
                                                  Md5Key(), Md5KeyLen(), NULLPTR, 0, NULLPTR,
                                                  ecn_active_, true, rto_ts_val_, ts_recent_);
                    }
                }
                if (copy.IsEmpty()) {
                    copy = seg.data.Clone();
                }
            } else {







                const buf::BufRef& orig = seg.data;
                if (!orig.IsEmpty()) {
                    const UInt32 ip_hdr_len = (6 == remote_.family) ? 40 : 20;
                    const UInt32 tcp_hdr_len = static_cast<UInt32>(orig.Data()[ip_hdr_len + 12] >> 4) * 4;
                    copy = BuildSegmentPacket(local_, remote_, seg.seq, rcv_nxt_,
                                              kFlagAck,
                                              orig.Data() + ip_hdr_len + tcp_hdr_len, tx_len,
                                              AdvertisedWindow(), rcv_wscale_,
                                              Md5Key(), Md5KeyLen(), NULLPTR, 0, NULLPTR, ecn_active_);
                }
            }
            if (!copy.IsEmpty() && sink_) {









                const bool pipe_empty = (0 == PipeInFlightBytes());












                const Byte old_is_retrans = seg.is_retrans;
                ++seg.retries;
                ++retransmit_count_;



                seg.sent_delivered = cc_.delivered;
                seg.sent_delivered_pkts = cc_.delivered_pkts;
                seg.pkt_count = PktCount(seg.len, peer_mss_);




                total_retrans_pkts_ += seg.pkt_count;
                seg.app_limited = (0 != cc_.app_limited) ? 1 : 0;
                seg.is_retrans = 1;


                PipeReaccountSeg(seg, seg.sacked, seg.lost, old_is_retrans);
                seg.rto = (0 == seg.rto) ? rto_ : seg.rto;
                if (seg.rto < kMaxRto) {
                    seg.rto *= 2;
                    if (seg.rto > kMaxRto) {
                        seg.rto = kMaxRto;

                    }
                }







                if (1 == seg.retries) {
                    cc_.lost += seg.len;



                    cc_.lost_pkts += seg.pkt_count;
                }





                seg.sent_at = 0;





                NotifyTxStart(pipe_empty);




                retrans_out_pkts_ += seg.pkt_count;










                if (fast_recovery_) {
                    prr_out_ += seg.pkt_count;
                }










                if (undo_retrans_ < 0) {
                    undo_retrans_ = 0;
                }
                undo_retrans_ += static_cast<Int32>(seg.pkt_count);







                const UInt32 rearm_rto = (0 == seg.rto) ? rto_ : seg.rto;


                sink_(std::move(copy));




                rto_deadline_ = now + rearm_rto;
                timers_dirty_.store(true, std::memory_order_relaxed);
            } else {


                rto_deadline_ = now + ((0 == seg.rto) ? rto_ : seg.rto);
                timers_dirty_.store(true, std::memory_order_relaxed);
            }
        }

        void TcpConn::ResplitRetransQueue(UInt16 new_mss) noexcept {






            if (retrans_queue_.empty() || 0 == new_mss) {
                return;
            }
            std::deque<SentSeg> resplit;
            while (!retrans_queue_.empty()) {
                SentSeg seg = std::move(retrans_queue_.front());
                retrans_queue_.pop_front();


                if (seg.len <= new_mss) {
                    resplit.push_back(std::move(seg));
                    continue;
                }







                const buf::BufRef& orig = seg.data;
                if (orig.IsEmpty()) {
                    resplit.push_back(std::move(seg));
                    continue;
                }
                const UInt32 ip_hdr_len = (6 == remote_.family) ? 40 : 20;
                const UInt32 tcp_hdr_len = static_cast<UInt32>(orig.Data()[ip_hdr_len + 12] >> 4) * 4;
                const Byte* payload = orig.Data() + ip_hdr_len + tcp_hdr_len;
                const UInt32 tcp_off = ip_hdr_len + tcp_hdr_len;
                if (orig.Len() < tcp_off) {
                    resplit.push_back(std::move(seg));
                    continue;
                }
                const UInt32 cap = Md5Enabled() ? ((new_mss > 20) ? (new_mss - 20) : 0) : new_mss;
                if (0 == cap) {
                    resplit.push_back(std::move(seg));
                    continue;
                }
                const UInt32 avail = orig.Len() - tcp_off;



                std::deque<SentSeg> parts;
                UInt32 off = 0;
                for (;;) {
                    if (off >= seg.len) {
                        break;
                    }
                    if (off >= avail) {
                        parts.clear();
                        break;
                    }
                    UInt32 chunk = seg.len - off;
                    if (chunk > cap) {
                        chunk = cap;
                    }
                    if (chunk > avail - off) {
                        chunk = avail - off;
                    }
                    SentSeg ns;
                    ns.seq = seg.seq + off;
                    ns.len = chunk;
                    ns.sent_at = seg.sent_at;
                    ns.rto = seg.rto;
                    ns.retries = seg.retries;


                    ns.sent_delivered = seg.sent_delivered;
                    ns.sent_delivered_pkts = seg.sent_delivered_pkts;
                    ns.pkt_count = PktCount(chunk, peer_mss_);
                    ns.lost = seg.lost;
                    ns.app_limited = seg.app_limited;
                    ns.is_retrans = seg.is_retrans;


                    ns.retrans_out_retired = seg.retrans_out_retired;
                    ns.data = BuildSegmentPacket(local_, remote_, ns.seq, rcv_nxt_,
                                                 kFlagAck,
                                                 payload + off, chunk,
                                                 AdvertisedWindow(), rcv_wscale_,
                                                 Md5Key(), Md5KeyLen(), NULLPTR, 0, NULLPTR, ecn_active_);
                    if (ns.data.IsEmpty()) {
                        parts.clear();
                        break;
                    }
                    parts.push_back(std::move(ns));
                    off += chunk;
                }
                if (parts.empty() && off < seg.len) {
                    resplit.push_back(std::move(seg));
                    continue;
                }
                for (SentSeg& ps : parts) {
                    resplit.push_back(std::move(ps));
                }
            }
            retrans_queue_ = std::move(resplit);




            pipe_sacked_bytes_ = 0;
            pipe_lost_bytes_ = 0;
            pipe_retrans_bytes_ = 0;
            for (const SentSeg& rs : retrans_queue_) {
                PipeAccountSeg(rs, +1);
            }
        }

        void TcpConn::OnRetransmitTimer(TimePoint now) noexcept {
            std::lock_guard<std::recursive_mutex> scope(syncobj_);


            if (TcpState::kClosed == state_) {
                return;
            }
            if (0 == rto_deadline_ || now < rto_deadline_) {
                return;
            }
            rto_deadline_ = 0;







            if (0 == snd_wnd_ && 0 != persist_deadline_) {
                return;
            }
            if (TcpState::kSynSent == state_) {


                if (syn_retries_ <= syn_retry_count_) {
                    Transition(TcpState::kClosed);
                    NotifyStateChanged();
                    timers_dirty_.store(true, std::memory_order_relaxed);
                    return;
                }
                ++syn_retry_count_;







                if (!tfo_syn_data_.empty()) {
                    if (has_tfo_cookie_) {
                        SendSegmentPacket(local_, remote_, iss_, 0,
                                          kFlagSyn | (ecn_requested_ ? (kFlagEce | kFlagCwr) : 0),
                                          tfo_syn_data_.data(),
                                          static_cast<UInt32>(tfo_syn_data_.size()),
                                          static_cast<UInt16>(window_ >> kWindowScaleOffer), sink_, kWindowScaleOffer,
                                          Md5Key(), Md5KeyLen(), NULLPTR, 0, tfo_cookie_);
                    } else {




                        SendSegmentPacket(local_, remote_, iss_, 0,
                                          kFlagSyn | (ecn_requested_ ? (kFlagEce | kFlagCwr) : 0),
                                          NULLPTR, 0,
                                          static_cast<UInt16>(window_ >> kWindowScaleOffer), sink_,
                                          kWindowScaleOffer, Md5Key(), Md5KeyLen(), NULLPTR, 0, NULLPTR);
                    }
                } else {
                    SendSegmentPacket(local_, remote_, iss_, 0,
                                      kFlagSyn | (ecn_requested_ ? (kFlagEce | kFlagCwr) : 0),
                                      NULLPTR, 0,
                                      static_cast<UInt16>(window_ >> kWindowScaleOffer), sink_,
                                      kWindowScaleOffer, Md5Key(), Md5KeyLen(), NULLPTR, 0, NULLPTR);
                }





                syn_rto_ = (0 == syn_rto_) ? rto_ : syn_rto_;
                if (syn_rto_ < kMaxRto) {
                    syn_rto_ *= 2;
                    if (syn_rto_ > kMaxRto) {
                        syn_rto_ = kMaxRto;
                    }
                }
                ArmRetransmit(now, syn_rto_);
                return;
            }
            if (TcpState::kSynRcvd == state_) {


                if (syn_retries_ <= syn_retry_count_) {
                    Transition(TcpState::kClosed);
                    NotifyStateChanged();
                    timers_dirty_.store(true, std::memory_order_relaxed);
                    return;
                }
                ++syn_retry_count_;





                Byte cookie[8];
                UInt32 bound[4];
                TfoBoundAddr(bound);
                tfo_.Generate(bound, cookie);
                SendSegmentPacket(local_, remote_, iss_, rcv_nxt_,
                                  kFlagSyn | kFlagAck | (ecn_requested_ ? kFlagEce : 0),
                                  NULLPTR, 0, AdvertisedWindow(), sink_, rcv_wscale_,
                                  Md5Key(), Md5KeyLen(), NULLPTR, 0, cookie, false,
                                  false, 0, 0, !sack_ok_);



                syn_rto_ = (0 == syn_rto_) ? rto_ : syn_rto_;
                if (syn_rto_ < kMaxRto) {
                    syn_rto_ *= 2;
                    if (syn_rto_ > kMaxRto) {
                        syn_rto_ = kMaxRto;
                    }
                }
                ArmRetransmit(now, syn_rto_);
                return;
            }
            if (TcpState::kFinWait1 == state_ || TcpState::kLastAck == state_ ||
                TcpState::kClosing == state_) {




                if (!retrans_queue_.empty()) {






                    RetransmitFront(now);
                    return;
                }







                if (kMaxDataRetries <= syn_retry_count_) {
                    Transition(TcpState::kClosed);
                    NotifyStateChanged();
                    timers_dirty_.store(true, std::memory_order_relaxed);
                    rto_deadline_ = 0;
                    return;
                }
                ++syn_retry_count_;
                SendSegment(snd_nxt_ - 1, rcv_nxt_, kFlagFin | kFlagAck, NULLPTR, 0);



                fin_rto_ = (0 == fin_rto_) ? rto_ : fin_rto_;
                if (fin_rto_ < kMaxRto) {
                    fin_rto_ *= 2;
                    if (fin_rto_ > kMaxRto) {
                        fin_rto_ = kMaxRto;
                    }
                }
                ArmRetransmit(now, fin_rto_);
                return;
            }
            if (retrans_queue_.empty()) {
                return;
            }

            undo_marker_ = false;










            if (!fast_recovery_ && !rto_pending_) {
                prior_cwnd_ = cc_.snd_cwnd;
                prior_ssthresh_ = cc_.snd_ssthresh;
            }








            if (!rto_pending_) {
                retrans_stamp_ts_ = 0;
            }
            rto_ts_val_ = static_cast<UInt32>(NowUs() / 1000);
            if (0 == retrans_stamp_ts_) {
                retrans_stamp_ts_ = rto_ts_val_;
            }
            rto_pending_ = true;






            rto_retx_end_ = retrans_queue_.empty()
                ? 0 : (retrans_queue_.front().seq + retrans_queue_.front().len);




























            for (SentSeg& s : retrans_queue_) {
                if (s.sacked >= s.len) {
                    continue;
                }
                if (0 == s.lost) {
                    s.lost = 1;
                    lost_out_pkts_ += s.pkt_count;

                    PipeReaccountSeg(s, s.sacked, 0, s.is_retrans);
                }
            }











            const bool reduce_this_loss =
                (0 == cc_.ca_state) ||
                !SeqLt(snd_una_, high_seq_) ||
                (4 == cc_.ca_state && 0 == icsk_retransmits_);
            if (reduce_this_loss) {
                CutCwnd();
            } else {

                const UInt32 pipe_pkts =
                    (PipeInFlightBytes() + peer_mss_ - 1) / peer_mss_;
                cc_.snd_cwnd = (0 < pipe_pkts) ? pipe_pkts + 1 : 1;
                cc_.snd_cwnd_cnt = 0;
            }
            ++icsk_retransmits_;
            SetCaState(4);


            high_seq_ = snd_nxt_;







            if (NULLPTR == cc_ops_ || NULLPTR == cc_ops_->ssthresh) {
                cc_.snd_cwnd = 1;
            }
            cc_.snd_cwnd_cnt = 0;
            fast_recovery_ = false;
            RetransmitFront(now, true);
        }

        bool TcpConn::VerifyMd5Segment(const Byte* key, UInt32 key_len,
                                       const Endpoint& local, const Endpoint& remote,
                                       Byte* t, UInt32 tcp_len) noexcept {
            if (NULLPTR == key || 0 == key_len) {
                return true;
            }

            const Byte data_offset = static_cast<Byte>(t[12] >> 4);
            const UInt32 hdr_len = data_offset * 4;
            if (hdr_len < 22 || hdr_len > tcp_len) {
                return false;
            }
            UInt32 md5_off = 0;
            bool found = false;
            UInt32 off = 20;
            while (off + 1 < hdr_len) {
                const Byte kind = t[off];
                if (0 == kind) {
                    break;
                }
                if (1 == kind) {
                    ++off;
                    continue;
                }
                const Byte opt_len = t[off + 1];
                if (opt_len < 2 || (off + opt_len) > hdr_len) {
                    return false;
                }
                if (19 == kind) {
                    if (18 != opt_len || (off + 18) > hdr_len) {
                        return false;
                    }
                    md5_off = off;
                    found = true;
                    break;
                }
                off += opt_len;
            }
            if (!found) {
                return false;
            }

            std::uint8_t saved[18];
            for (UInt32 i = 0; i < 18; ++i) {
                saved[i] = t[md5_off + i];
            }
            for (UInt32 i = 0; i < 16; ++i) {
                t[md5_off + 2 + i] = 0;
            }
            const Byte saved_csum0 = t[16];
            const Byte saved_csum1 = t[17];
            t[16] = 0;
            t[17] = 0;
            const bool is_v6 = (6 == remote.family);
            Byte pseudo[40];
            UInt32 pseudo_len = 0;
            if (is_v6) {
                for (UInt32 i = 0; i < 4; ++i) {

                    const UInt32 src = remote.addr[i];
                    const UInt32 dst = local.addr[i];
                    Byte* sp = pseudo + i * 4;
                    Byte* dp = pseudo + 16 + i * 4;
                    sp[0] = static_cast<Byte>(src >> 24);
                    sp[1] = static_cast<Byte>(src >> 16);
                    sp[2] = static_cast<Byte>(src >> 8);
                    sp[3] = static_cast<Byte>(src & 0xFF);
                    dp[0] = static_cast<Byte>(dst >> 24);
                    dp[1] = static_cast<Byte>(dst >> 16);
                    dp[2] = static_cast<Byte>(dst >> 8);
                    dp[3] = static_cast<Byte>(dst & 0xFF);
                }
                pseudo[32] = static_cast<Byte>(tcp_len >> 24);
                pseudo[33] = static_cast<Byte>(tcp_len >> 16);
                pseudo[34] = static_cast<Byte>(tcp_len >> 8);
                pseudo[35] = static_cast<Byte>(tcp_len & 0xFF);
                pseudo[36] = 0;
                pseudo[37] = 0;
                pseudo[38] = 0;
                pseudo[39] = kProtoTcp;
                pseudo_len = 40;
            } else {
                pseudo[0] = static_cast<Byte>(remote.addr[0] >> 24);
                pseudo[1] = static_cast<Byte>(remote.addr[0] >> 16);
                pseudo[2] = static_cast<Byte>(remote.addr[0] >> 8);
                pseudo[3] = static_cast<Byte>(remote.addr[0] & 0xFF);
                pseudo[4] = static_cast<Byte>(local.addr[0] >> 24);
                pseudo[5] = static_cast<Byte>(local.addr[0] >> 16);
                pseudo[6] = static_cast<Byte>(local.addr[0] >> 8);
                pseudo[7] = static_cast<Byte>(local.addr[0] & 0xFF);
                pseudo[8] = 0;
                pseudo[9] = kProtoTcp;
                pseudo[10] = static_cast<Byte>((tcp_len >> 8) & 0xFF);
                pseudo[11] = static_cast<Byte>(tcp_len & 0xFF);
                pseudo_len = 12;
            }
            Md5Ctx ctx;
            Md5Init(ctx);
            Md5Update(ctx, pseudo, pseudo_len);
            Md5Update(ctx, t, tcp_len);
            Md5Update(ctx, key, key_len);
            std::uint8_t digest[16];
            Md5Final(ctx, digest);
            t[16] = saved_csum0;
            t[17] = saved_csum1;
            for (UInt32 i = 0; i < 18; ++i) {
                t[md5_off + i] = saved[i];
            }





            Byte diff = 0;
            for (UInt32 i = 0; i < 16; ++i) {
                diff |= static_cast<Byte>(saved[i + 2] ^ digest[i]);
            }
            return 0 == diff;
        }

        bool TcpConn::TrimOooToFrontier() noexcept {
            bool changed = false;
            const auto trim = [&](std::map<UInt32, OutSeg>::iterator current) noexcept {
                const UInt32 skipped = rcv_nxt_ - current->first;
                const UInt32 length = static_cast<UInt32>(current->second.data.size());
                changed = true;
                if (skipped > length || (skipped == length && !current->second.fin)) {
                    ooo_bytes_ -= length;
                    ooo_.erase(current);
                    return;
                }


                auto node = ooo_.extract(current);
                auto& segment = node.mapped();
                segment.data.erase(segment.data.begin(), segment.data.begin() + skipped);
                ooo_bytes_ -= skipped;
                node.key() = rcv_nxt_;
                auto existing = ooo_.find(rcv_nxt_);
                if (existing == ooo_.end()) {
                    ooo_.insert(std::move(node));
                } else if (segment.data.size() > existing->second.data.size()) {
                    ooo_bytes_ -= static_cast<UInt32>(existing->second.data.size());
                    existing->second = std::move(segment);
                } else {
                    if (segment.data.size() == existing->second.data.size()) {
                        existing->second.fin |= segment.fin;
                    }
                    ooo_bytes_ -= static_cast<UInt32>(segment.data.size());
                }
            };




            for (;;) {
                const auto boundary = ooo_.lower_bound(rcv_nxt_);
                if (boundary == ooo_.begin()) break;
                const auto previous = std::prev(boundary);
                if (!SeqLt(previous->first, rcv_nxt_)) break;
                trim(previous);
            }
            while (!ooo_.empty()) {
                const auto last = std::prev(ooo_.end());
                if (!SeqLt(last->first, rcv_nxt_)) break;
                trim(last);
            }
            return changed;
        }

        bool TcpConn::ProcessClosingData(const Byte* payload, UInt32 payload_len, UInt32 seq,
                                         bool has_fin, TimePoint now, UInt32 ts_val) noexcept {










            (void)now;
            if (0 == payload_len) {
                if (!has_fin) {
                    return false;
                }
                if (seq == rcv_nxt_) {


                    ++rcv_nxt_;
                    SendSegment(snd_nxt_, rcv_nxt_, AckFlags(), NULLPTR, 0);
                    return true;
                }
                if (SeqLt(seq, rcv_nxt_)) {

                    SendSegment(snd_nxt_, rcv_nxt_, AckFlags(), NULLPTR, 0);
                    return false;
                }







                const UInt32 wnd_end = rcv_nxt_ + rcv_wnd_;
                if (SeqLt(seq, wnd_end) || seq == wnd_end) {
                    if (ooo_.find(seq) == ooo_.end()) {
                        OutSeg entry;
                        entry.fin = true;
                        ooo_[seq] = std::move(entry);
                    }
                }
                SendSegment(snd_nxt_, rcv_nxt_, AckFlags(), NULLPTR, 0);
                return false;
            }
            if (seq == rcv_nxt_) {



                const UInt32 prev_in = rcv_nxt_;
                rcv_nxt_ += payload_len;
                if (recv_cb_ && !recv_cb_(payload, payload_len)) {





                    rcv_nxt_ = prev_in;
                    rcv_blocked_ = true;
                    return false;
                }
                if (rcv_blocked_) {
                    ArmWindowUpdateAck(now);
                }
                rcv_blocked_ = false;
                while (!ooo_.empty()) {
                    TrimOooToFrontier();
                    auto it = ooo_.find(rcv_nxt_);
                    if (it == ooo_.end()) {
                        break;
                    }
                    const OutSeg& seg = it->second;
                    const bool fin = seg.fin;
                    if (0 == seg.data.size()) {



                        ooo_.erase(it);
                        if (fin) {
                            ++rcv_nxt_;
                            SendSegment(snd_nxt_, rcv_nxt_, AckFlags(), NULLPTR, 0);
                            return true;
                        }
                        continue;
                    }
                    const UInt32 prev_drain = rcv_nxt_;
                    rcv_nxt_ += static_cast<UInt32>(seg.data.size());

                    if (recv_cb_ && !recv_cb_(seg.data.data(), static_cast<UInt32>(seg.data.size()))) {


                        rcv_nxt_ = prev_drain;
                                rcv_blocked_ = true;
                                ArmWindowUpdateAck(now);
                                ooo_bytes_ -= static_cast<UInt32>(seg.data.size());
                        ooo_.erase(it);
                        break;
                    }
                    if (TcpState::kClosed == state_) {

                        return false;
                    }
                    ooo_bytes_ -= static_cast<UInt32>(seg.data.size());
                    ooo_.erase(it);
                    if (fin) {




                        ++rcv_nxt_;
                        SendSegment(snd_nxt_, rcv_nxt_, AckFlags(), NULLPTR, 0);
                        return true;
                    }
                }
                SendSegment(snd_nxt_, rcv_nxt_, AckFlags(), NULLPTR, 0);
            } else if (SeqLt(seq, rcv_nxt_)) {









                const UInt32 seg_end = seq + payload_len;
                if (SeqLt(rcv_nxt_, seg_end)) {
                    const UInt32 trim_off = rcv_nxt_ - seq;
                    const UInt32 fresh = payload_len - trim_off;
                    const UInt32 prev_trim = rcv_nxt_;
                    rcv_nxt_ = seg_end;
                    if (0 == fresh || !recv_cb_ || recv_cb_(payload + trim_off, fresh)) {


                        while (!ooo_.empty()) {
                            TrimOooToFrontier();
                            auto it = ooo_.find(rcv_nxt_);
                            if (it == ooo_.end()) {
                                break;
                            }
                            const OutSeg& seg = it->second;
                            const bool fin = seg.fin;
                            if (0 == seg.data.size()) {


                                ooo_.erase(it);
                                if (fin) {
                                    ++rcv_nxt_;
                                    SendSegment(snd_nxt_, rcv_nxt_, AckFlags(), NULLPTR, 0);
                                    return true;
                                }
                                continue;
                            }
                            const UInt32 prev_drain = rcv_nxt_;
                            rcv_nxt_ += static_cast<UInt32>(seg.data.size());
                            if (recv_cb_ && !recv_cb_(seg.data.data(), static_cast<UInt32>(seg.data.size()))) {



                                rcv_nxt_ = prev_drain;
                                rcv_blocked_ = true;
                                ArmWindowUpdateAck(now);
                                ooo_bytes_ -= static_cast<UInt32>(seg.data.size());
                                ooo_.erase(it);
                                break;
                            }
                            if (TcpState::kClosed == state_) {

                                return false;
                            }
                            ooo_bytes_ -= static_cast<UInt32>(seg.data.size());
                            ooo_.erase(it);
                            if (fin) {
                                ++rcv_nxt_;
                                SendSegment(snd_nxt_, rcv_nxt_, AckFlags(), NULLPTR, 0);
                                return true;
                            }
                        }
                    } else {


                        rcv_nxt_ = prev_trim;
                        rcv_blocked_ = true;
                    }
                }
                SendSegment(snd_nxt_, rcv_nxt_, AckFlags(), NULLPTR, 0);
            } else {





                const UInt32 wnd_end = rcv_nxt_ + rcv_wnd_;
                if (SeqLt(seq, wnd_end) || seq == wnd_end) {
                    if ((ooo_bytes_ + payload_len) <= OooCapacity(window_)) {




                        auto existing = ooo_.find(seq);
                        if (existing != ooo_.end()) {
                            ooo_bytes_ -= static_cast<UInt32>(existing->second.data.size());
                        }
                        OutSeg entry;
                        entry.data.assign(payload, payload + payload_len);



                        entry.fin = has_fin;



                        entry.ts_val = ts_val;
                        ooo_[seq] = std::move(entry);
                        ooo_bytes_ += payload_len;
                    }
                }
                SendSegment(snd_nxt_, rcv_nxt_, AckFlags(), NULLPTR, 0);
            }
            return false;
        }

        void TcpConn::SetCaState(Byte new_state) noexcept {
            if (cc_.ca_state == new_state) {
                return;
            }
            cc_.ca_state = new_state;
            if (NULLPTR != cc_ops_ && NULLPTR != cc_ops_->set_state) {
                cc_ops_->set_state(&cc_, new_state);
            }
        }

        void TcpConn::EndCwndReduction() noexcept {





































            if (NULLPTR != cc_ops_ && NULLPTR != cc_ops_->cong_control) {
                return;
            }
            if (cc_.snd_ssthresh < 0x7FFFFFFFu &&
                (2 == cc_.ca_state || !episode_undone_)) {
                cc_.snd_cwnd = cc_.snd_ssthresh;
            }



            if (NULLPTR != cc_ops_ && NULLPTR != cc_ops_->cwnd_event) {
                cc_ops_->cwnd_event(&cc_, cc::kCaEventCompleteCwr);
            }
        }

        bool TcpConn::TcpMayUndo(const TcpOpts* opts) noexcept {



















            (void)opts;
            if (!undo_marker_) {
                return false;
            }
            return undo_retrans_ <= 0;
        }

        void TcpConn::CutCwnd() noexcept {












            const UInt32 pipe_bytes = PipeInFlightBytes();

            UInt32 ssthresh = cc_.snd_cwnd >> 1;
            if (ssthresh < 2) {
                ssthresh = 2;
            }
            if (NULLPTR != cc_ops_ && NULLPTR != cc_ops_->ssthresh) {








                cc_.prior_ssthresh = cc_.snd_ssthresh;
                cc_.prior_cwnd = cc_.snd_cwnd;
                cc_.snd_ssthresh = cc_ops_->ssthresh(&cc_);


                if (NULLPTR != cc_ops_->cwnd_event) {
                    cc_ops_->cwnd_event(&cc_, cc::kCaEventLoss);
                }
                const UInt32 inflight_now = (pipe_bytes + peer_mss_ - 1) / peer_mss_;
                cc_.snd_cwnd = (0 < inflight_now) ? inflight_now + 1 : 1;
            } else {
                cc_.snd_ssthresh = ssthresh;
                if (NULLPTR != cc_ops_ && NULLPTR != cc_ops_->cwnd_event) {
                    cc_ops_->cwnd_event(&cc_, cc::kCaEventLoss);
                }
                if (cc_.snd_cwnd > cc_.snd_ssthresh) {
                    cc_.snd_cwnd = cc_.snd_ssthresh;
                }
                if (1 > cc_.snd_cwnd) {
                    cc_.snd_cwnd = 1;
                }
            }
            cc_.snd_cwnd_cnt = 0;



            undo_retrans_ = (retrans_out_pkts_ > 0)
                ? static_cast<Int32>(retrans_out_pkts_) : -1;




            episode_undone_ = false;
        }

        void TcpConn::RetransmitEarliestMissing(TimePoint now, const TcpOpts* opts) noexcept {





            if (retrans_queue_.empty()) {
                return;
            }
            const UInt32 mss = peer_mss_;
            UInt32 missing = 0;
            if (NULLPTR != opts && 0 < opts->sack_count) {











                const UInt32 base = snd_una_;
                const UInt64 kWrap = 1ull << 32;
                UInt64 cursor = static_cast<UInt64>(base);
                UInt64 retx;
                if (0 == sack_retx_next_ || SeqLt(sack_retx_next_, base)) {


                    retx = static_cast<UInt64>(base);
                } else {
                    retx = static_cast<UInt64>(sack_retx_next_);
                }
                const Byte n = opts->sack_count;
                for (Byte b = 0; b < n; ++b) {
                    const UInt32 raw_left = opts->sack[b][0];
                    const UInt32 raw_right = opts->sack[b][1];
                    const bool left_past = SeqLt(raw_left, base);
                    const bool right_past = SeqLt(raw_right, base);
                    if (left_past && right_past) {
                        continue;
                    }
                    UInt64 left = left_past ? (static_cast<UInt64>(raw_left) + kWrap) : static_cast<UInt64>(raw_left);
                    UInt64 right = right_past ? (static_cast<UInt64>(raw_right) + kWrap) : static_cast<UInt64>(raw_right);
                    if (left > right) {



                        left = static_cast<UInt64>(base);
                    }
                    if (retx < cursor) {





                        missing = static_cast<UInt32>(cursor);
                        break;
                    }
                    if (retx < left) {

                        missing = static_cast<UInt32>(retx < cursor ? cursor : retx);
                        break;
                    }
                    cursor = right;
                }
                if (0 == missing) {






                    missing = static_cast<UInt32>(retx < cursor ? cursor : retx);
                }
            }
            if (0 == missing) {
                missing = snd_una_;
            }







            for (UInt32 attempt = 0; attempt < 2; ++attempt) {

                for (SentSeg& seg : retrans_queue_) {
                    if (!SeqLt(missing, seg.seq) && SeqLt(missing, seg.seq + seg.len)) {




                        if (0 == snd_wnd_) {
                            return;
                        }









                        const UInt32 seg_off = missing - seg.seq;
                        const UInt32 avail = seg.len - seg_off;
                        const UInt32 tx_len = (avail < snd_wnd_) ? avail : snd_wnd_;







                        if (missing == last_retx_seq_ && tx_len == last_retx_len_) {
                            sack_retx_next_ = missing + tx_len;
                            return;
                        }
                        buf::BufRef copy;
                        if (0 == seg_off && seg.len == tx_len) {







                            const buf::BufRef& orig = seg.data;
                            const UInt32 ip_hdr_len = (6 == remote_.family) ? 40 : 20;
                            const UInt32 tcp_hdr_len = static_cast<UInt32>(orig.Data()[ip_hdr_len + 12] >> 4) * 4;



                            const Byte orig_flags = orig.Data()[ip_hdr_len + 13];
                            const UInt16 retx_flags =
                                static_cast<UInt16>(kFlagAck | (cwr_pending_ ? kFlagCwr : 0) |
                                                    (orig_flags & (kFlagPsh | kFlagUrg)));
                            copy = BuildSegmentPacket(local_, remote_, seg.seq, rcv_nxt_,
                                                      retx_flags,
                                                      orig.Data() + ip_hdr_len + tcp_hdr_len, seg.len,
                                                      AdvertisedWindow(), rcv_wscale_,
                                                      Md5Key(), Md5KeyLen(), NULLPTR, 0, NULLPTR, ecn_active_);
                        } else {






                            const buf::BufRef& orig = seg.data;
                            if (!orig.IsEmpty()) {
                                const UInt32 ip_hdr_len = (6 == remote_.family) ? 40 : 20;
                                const UInt32 tcp_hdr_len = static_cast<UInt32>(orig.Data()[ip_hdr_len + 12] >> 4) * 4;
                                copy = BuildSegmentPacket(local_, remote_, missing, rcv_nxt_,
                                                          kFlagAck,
                                                          orig.Data() + ip_hdr_len + tcp_hdr_len + seg_off, tx_len,
                                                          AdvertisedWindow(), rcv_wscale_,
                                                          Md5Key(), Md5KeyLen(), NULLPTR, 0, NULLPTR, ecn_active_);
                            }
                        }
                        if (!copy.IsEmpty() && sink_) {




                            const bool pipe_empty = (0 == PipeInFlightBytes());








                            ++retransmit_count_;
                            const Byte old_is_retrans = seg.is_retrans;
                            ++seg.retries;





                            if (1 == seg.retries) {
                                cc_.lost += tx_len;

                                cc_.lost_pkts += PktCount(tx_len, peer_mss_);
                            }



                            seg.sent_at = 0;
                            seg.sent_delivered = cc_.delivered;
                            seg.sent_delivered_pkts = cc_.delivered_pkts;
                            seg.pkt_count = PktCount(seg.len, peer_mss_);
                            seg.app_limited = (0 != cc_.app_limited) ? 1 : 0;
                            seg.is_retrans = 1;


                            PipeReaccountSeg(seg, seg.sacked, seg.lost, old_is_retrans);
                            sack_retx_next_ = missing + tx_len;
                            last_retx_seq_ = missing;
                            last_retx_len_ = tx_len;






                            dsack_retx_seq_ = missing;
                            dsack_retx_len_ = tx_len;



                            ArmRetransmit(now);




                            NotifyTxStart(pipe_empty);



                            retrans_out_pkts_ += seg.pkt_count;


                            total_retrans_pkts_ += seg.pkt_count;





                            if (fast_recovery_) {
                                prr_out_ += seg.pkt_count;
                            }



                            if (undo_retrans_ < 0) {
                                undo_retrans_ = 0;
                            }
                            undo_retrans_ += static_cast<Int32>(seg.pkt_count);


                            sink_(std::move(copy));
                        }
                        return;
                    }
                }

                if (0 != attempt || !SeqLt(snd_una_, missing)) {
                    sack_retx_next_ = 0;
                    return;
                }

                sack_retx_next_ = 0;
                missing = snd_una_;
            }
            (void)mss;
        }

        void TcpConn::RackDetectLoss(TimePoint now) noexcept {





















            if (!sack_ok_ || 0 == rack_seq_ || fast_recovery_ ||
                2 == cc_.ca_state || 4 == cc_.ca_state || rto_pending_ ||
                retrans_queue_.empty()) {
                return;
            }
            bool lost = false;
            for (SentSeg& seg : retrans_queue_) {
                if (seg.sacked >= seg.len) {
                    continue;
                }
                if (!SeqLt(seg.seq, rack_seq_)) {
                    break;
                }


















                if (rack_time_ > seg.sent_at && rack_time_ - seg.sent_at > rack_reo_wnd_) {
                    lost = true;



                    if (0 == seg.lost) {
                        seg.lost = 1;
                        lost_out_pkts_ += seg.pkt_count;

                        PipeReaccountSeg(seg, seg.sacked, 0, seg.is_retrans);
                    }
                }
            }
            if (!lost) {
                return;
            }






            if (!fast_recovery_ && !rto_pending_) {
                prior_cwnd_ = cc_.snd_cwnd;
                prior_ssthresh_ = cc_.snd_ssthresh;
            }




















            undo_marker_ = true;
            undo_retrans_ = (retrans_out_pkts_ > 0)
                ? static_cast<Int32>(retrans_out_pkts_) : -1;



            rto_pending_ = false;
            rto_retx_end_ = 0;
            retrans_stamp_ts_ = 0;





            CutCwnd();
            SetCaState(3);

            high_seq_ = snd_nxt_;
            fast_recovery_ = true;







            recover_fs_ = PktCount(snd_nxt_ - snd_una_, peer_mss_);
            prr_delivered_ = 0;
            prr_out_ = 0;
            sack_retx_next_ = snd_una_;
            last_retx_seq_ = 0;
            last_retx_len_ = 0;
            RetransmitEarliestMissing(now, NULLPTR);
            ++rack_losses_;
        }

        void TcpConn::OnAckReceived(UInt32 ack, bool ece, TimePoint now, const TcpOpts* opts) noexcept {






            if (SeqLt(snd_nxt_, ack)) {
                return;
            }






            const UInt64 prior_in_flight_bytes =
                static_cast<UInt64>(PipeInFlightBytes());




            const UInt64 delivered_bytes_at_entry = cc_.delivered;
            const UInt64 delivered_pkts_at_entry = cc_.delivered_pkts;






            if (NULLPTR != opts && 0 < opts->sack_count) {
                UInt32 sack_new_pkts = 0;
































                const UInt32 ds_sl = opts->sack[0][0];
                const UInt32 ds_sr = opts->sack[0][1];






















                const bool dsack_plain = SeqLt(ds_sl, ack);
                bool dsack_ofo = false;
                if (!dsack_plain && 1 < opts->sack_count) {
                    const UInt32 sl1 = opts->sack[1][0];
                    const UInt32 sr1 = opts->sack[1][1];


                    if (!SeqLt(sr1, ds_sr) && !SeqLt(ds_sl, sl1)) {
                        dsack_ofo = true;
                    }
                }
                if ((dsack_plain || dsack_ofo) && SeqLt(ds_sl, ds_sr)) {
                    const UInt32 ds_len = ds_sr - ds_sl;
                    if (ds_len <= max_window_) {
                        const UInt32 dup_segs = (0 < peer_mss_ && ds_len > peer_mss_)
                            ? ((ds_len + peer_mss_ - 1) / peer_mss_) : 1u;
                        dsack_dups_ += dup_segs;
                        if (dsack_dups_ <= total_retrans_pkts_) {
                            sack_new_pkts += dup_segs;


































                            if (undo_marker_ && 0 < undo_retrans_ &&
                                !SeqLt(snd_una_, ds_sr)) {
                                undo_retrans_ = (undo_retrans_ > static_cast<Int32>(dup_segs))
                                    ? undo_retrans_ - static_cast<Int32>(dup_segs) : 0;
                            }























                            if (undo_marker_ && 0 < undo_retrans_) {
                                for (const SentSeg& seg : retrans_queue_) {
                                    if (0 == seg.retries) {
                                        continue;
                                    }
                                    const UInt32 seg_end = seg.seq + seg.len;
                                    if (SeqLt(ds_sr, seg.seq)) {
                                        break;
                                    }
                                    if (SeqLt(ds_sl, seg_end) && SeqLt(seg.seq, ds_sr)) {
                                        undo_retrans_ = (undo_retrans_ > static_cast<Int32>(seg.pkt_count))
                                            ? undo_retrans_ - static_cast<Int32>(seg.pkt_count) : 0;
                                        if (0 >= undo_retrans_) {
                                            break;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                for (Byte b = 0; b < opts->sack_count; ++b) {
                    const UInt32 sl = opts->sack[b][0];
                    const UInt32 sr = opts->sack[b][1];
                    if (SeqLt(sr, sl)) {
                        continue;
                    }
                    for (SentSeg& seg : retrans_queue_) {




                        if (!SeqLt(seg.seq, sr)) {
                            break;
                        }
                        const UInt32 seg_end = seg.seq + seg.len;
                        const UInt32 lo = SeqLt(seg.seq, sl) ? sl : seg.seq;
                        const UInt32 hi = SeqLt(seg_end, sr) ? seg_end : sr;
                        if (SeqLt(lo, hi)) {
                            const UInt32 ov = hi - lo;
                            const UInt32 room = seg.len - seg.sacked;
                            const UInt32 add = (ov < room) ? ov : room;
                            if (0 < add) {
                                const UInt32 before = seg.sacked;
                                const Byte before_lost = seg.lost;
                                const Byte before_is_retrans = seg.is_retrans;
                                seg.sacked += add;







                                if (before < seg.len && seg.len <= seg.sacked) {
                                    sack_new_pkts += PktCount(seg.len, peer_mss_);















                                    if (0 != seg.lost) {
                                        seg.lost = 0;
                                        lost_out_pkts_ = (lost_out_pkts_ >= seg.pkt_count)
                                            ? lost_out_pkts_ - seg.pkt_count : 0;



                                        if (0 != seg.is_retrans &&
                                            0 == seg.retrans_out_retired) {
                                            seg.retrans_out_retired = 1;
                                            retrans_out_pkts_ = (retrans_out_pkts_ >= seg.pkt_count)
                                                ? retrans_out_pkts_ - seg.pkt_count : 0;
                                        }
                                    }
                                }


                                PipeReaccountSeg(seg, before, before_lost, before_is_retrans);
                            }
                        }
                    }
                }


                cc_.delivered_pkts += sack_new_pkts;
            }





            ClearAppLimitedMarker();








            if (sack_ok_) {
                UInt32 delivered_end = snd_una_;
                if (NULLPTR != opts) {
                    for (Byte b = 0; b < opts->sack_count; ++b) {
                        if (SeqLt(delivered_end, opts->sack[b][1])) {
                            delivered_end = opts->sack[b][1];
                        }
                    }
                }
                if (SeqLt(rack_seq_, delivered_end) && snd_nxt_ != snd_una_) {










                    for (auto it = retrans_queue_.rbegin();
                         it != retrans_queue_.rend(); ++it) {
                        if (it->seq + it->len == delivered_end) {
                            rack_seq_ = delivered_end;
                            rack_time_ = now;
                            break;
                        }


                        if (SeqLt(it->seq + it->len, delivered_end)) {
                            break;
                        }
                    }
                    if (rack_seq_ == delivered_end) {
                        const UInt32 rtt_min = (0 < cc_.rtt_min_us) ? cc_.rtt_min_us
                            : ((0 < srtt_) ? srtt_ : 1000);
                        const UInt32 target = (rtt_min / 4 > 1000) ? (rtt_min / 4) : 1000;
                        rack_reo_wnd_ = (0 == rack_reo_wnd_) ? target
                            : ((target < rack_reo_wnd_) ? target : rack_reo_wnd_);
                    }
                }
            }


















            if (sack_ok_ && NULLPTR != opts && 0 < opts->sack_count &&
                !SeqLt(ack, opts->sack[0][1]) && 0 < prior_cwnd_) {
                const UInt32 ds_l = opts->sack[0][0];
                const UInt32 ds_r = opts->sack[0][1];
                bool dsack_overlap = (0 != dsack_retx_len_) &&
                    SeqLt(ds_l, dsack_retx_seq_ + dsack_retx_len_) &&
                    SeqLt(dsack_retx_seq_, ds_r);
                if (!dsack_overlap) {
                    for (const SentSeg& seg : retrans_queue_) {
                        if (0 == seg.retries) {
                            continue;
                        }
                        if (SeqLt(ds_r, seg.seq)) {
                            break;
                        }
                        if (SeqLt(ds_l, seg.seq + seg.len) && SeqLt(seg.seq, ds_r)) {
                            dsack_overlap = true;
                            break;
                        }
                    }
                }























                if (undo_marker_ && undo_retrans_ <= 0 && dsack_overlap && !rto_pending_) {






                    cc_.snd_cwnd = (prior_cwnd_ > cc_.snd_cwnd) ? prior_cwnd_ : cc_.snd_cwnd;
                    if (prior_ssthresh_ > cc_.snd_ssthresh) {
                        cc_.snd_ssthresh = prior_ssthresh_;
                    }
                    undo_marker_ = false;
                    episode_undone_ = true;
                    fast_recovery_ = false;
                    sack_retx_next_ = 0;
                    dup_acks_ = 0;




                    if (3 == cc_.ca_state) {
                        SetCaState(0);
                    }
                    high_seq_ = 0;


                    rto_pending_ = false;
                    rto_retx_end_ = 0;
                    retrans_stamp_ts_ = 0;
                    ++dsack_undos_;
                }
            }


















            if (ece && ecn_active_) {
                prior_ssthresh_ = 0;
                undo_marker_ = false;
                undo_retrans_ = -1;


                rto_pending_ = false;
                rto_retx_end_ = 0;
                retrans_stamp_ts_ = 0;
            }
            if (ece && ecn_active_ &&
                (0 == ecn_reduce_at_ || now - ecn_reduce_at_ >= srtt_)) {










                const bool enter_cwr = (cc_.ca_state < 2);
                if (enter_cwr) {


                    prior_cwnd_ = cc_.snd_cwnd;
                    high_seq_ = snd_nxt_;
                    prr_delivered_ = 0;
                    prr_out_ = 0;

                    recover_fs_ = PktCount(snd_nxt_ - snd_una_, peer_mss_);
                    episode_undone_ = false;
                }
                if (NULLPTR != cc_ops_) {
                    if (NULLPTR != cc_ops_->cwnd_event) {
                        cc_ops_->cwnd_event(&cc_, cc::kCaEventEcnCe);
                    }
                    if (NULLPTR != cc_ops_->ssthresh) {
                        cc_.snd_ssthresh = cc_ops_->ssthresh(&cc_);
                    }






                    if (cc_.snd_cwnd > cc_.snd_ssthresh) {
                        cc_.snd_cwnd = cc_.snd_ssthresh;
                    }
                    if (1 > cc_.snd_cwnd) {
                        cc_.snd_cwnd = 1;
                    }
                } else {
                    UInt32 half = cc_.snd_cwnd / 2;
                    if (half < 2) {
                        half = 2;
                    }
                    cc_.snd_ssthresh = half;
                    if (cc_.snd_cwnd > cc_.snd_ssthresh) {
                        cc_.snd_cwnd = cc_.snd_ssthresh;
                    }
                    if (1 > cc_.snd_cwnd) {
                        cc_.snd_cwnd = 1;
                    }
                    cc_.snd_cwnd_cnt = 0;
                }
                if (enter_cwr) {


                    SetCaState(2);
                }
                ecn_reduce_at_ = now;
                cwr_pending_ = true;
            }
            if (SeqLt(ack, snd_una_)) {




                if (0 < snd_wnd_) {
                    persist_deadline_ = 0;
                    persist_interval_ = persist_base_;
                }
                if (0 < pending_send_.size()) {
                    FlushPendingSend(now);
                }
                return;
            }
            if (ack != snd_una_) {
















                if (rto_pending_) {
                    const bool adjudicated =
                        (0 != rto_retx_end_ && !SeqLt(ack, rto_retx_end_)) ||
                        retrans_queue_.empty();
                    if (adjudicated) {
                        const bool have_ts = timestamps_ok_ && NULLPTR != opts &&
                                             opts->has_timestamp && 0 != opts->ts_ecr;
                        const bool spurious = have_ts && 0 != retrans_stamp_ts_ &&
                                              SeqLt(opts->ts_ecr, retrans_stamp_ts_);
                        if (spurious) {
                            if (NULLPTR != cc_ops_ && NULLPTR != cc_ops_->undo_cwnd &&
                                0 != prior_cwnd_) {
                                cc_.snd_cwnd = cc_ops_->undo_cwnd(&cc_);
                            } else {
                                cc_.snd_cwnd = prior_cwnd_;
                            }
                            if (prior_ssthresh_ > cc_.snd_ssthresh) {
                                cc_.snd_ssthresh = prior_ssthresh_;
                            }
                            episode_undone_ = true;






                            icsk_retransmits_ = 0;
                        }
                        rto_pending_ = false;
                        rto_retx_end_ = 0;
                        retrans_stamp_ts_ = 0;








                        if (spurious && 4 == cc_.ca_state) {
                            SetCaState(0);
                            high_seq_ = 0;
                        }
                    }
                }


                const UInt32 ack_advance = ack - snd_una_;







                bool prior_sacked_out = false;
                if (0 < ack_advance && ack_advance < peer_mss_) {
                    for (const SentSeg& s : retrans_queue_) {
                        if (0 < s.sacked) {
                            prior_sacked_out = true;
                            break;
                        }
                    }
                }
                UInt32 popped_count = 0;
                UInt32 popped_pkts = 0;
                UInt32 newest_len = 0;
                UInt64 newest_sent_delivered = 0;
                UInt64 newest_sent_delivered_pkts = 0;
                Byte newest_app_limited = 0;
                batch_retrans_ = false;
                UInt32 rtt_sample = 0;




                if (timestamps_ok_ && NULLPTR != opts && opts->has_timestamp && 0 != opts->ts_ecr &&
                    (retrans_queue_.empty() || 0 == retrans_queue_.front().retries)) {
                    const UInt32 rtt_ms = static_cast<UInt32>(now / 1000 - opts->ts_ecr);
                    if (rtt_ms < (3600u * 1000)) {
                        rtt_sample = rtt_ms * 1000;
                    }
                }
                while (!retrans_queue_.empty()) {
                    SentSeg& front = retrans_queue_.front();
                    const UInt32 seg_end = front.seq + front.len;
                    if (SeqLt(seg_end, ack) || seg_end == ack) {
                        if (0 != front.sent_at && now >= front.sent_at) {
                            rtt_sample = static_cast<UInt32>(now - front.sent_at);
                        }
                        ++popped_count;
                        newest_len = front.len;
                        newest_app_limited = front.app_limited;



                        if (0 != front.lost) {
                            lost_out_pkts_ = (lost_out_pkts_ >= front.pkt_count)
                                ? lost_out_pkts_ - front.pkt_count : 0;
                        }
                        if (0 != front.is_retrans && 0 == front.retrans_out_retired) {
                            retrans_out_pkts_ = (retrans_out_pkts_ >= front.pkt_count)
                                ? retrans_out_pkts_ - front.pkt_count : 0;
                        }





                        {
                            const UInt32 unsacked = front.len - front.sacked;
                            if (0 < unsacked) {
                                popped_pkts += PktCount(unsacked, peer_mss_);
                            }
                        }
                        if (front.sent_delivered > newest_sent_delivered) {
                            newest_sent_delivered = front.sent_delivered;
                        }
                        if (front.sent_delivered_pkts > newest_sent_delivered_pkts) {
                            newest_sent_delivered_pkts = front.sent_delivered_pkts;
                        }


                        if (0 != front.is_retrans) {
                            batch_retrans_ = true;
                        }


                        PipeAccountSeg(front, -1);
                        retrans_queue_.pop_front();
                        if (retrans_queue_.empty()) {
                            first_outstanding_ = 0;
                        }
                        continue;
                    }
                    break;
                }
                const UInt32 acked = ack_advance;


                const UInt64 old_rate = cc_.pacing_rate;
                if (0 < rtt_sample) {
                    UpdateRto(rtt_sample);
                    cc_.srtt_us = srtt_;
                    cc_.mdev_us = rttvar_;
                    if (0 == cc_.rtt_min_us || rtt_sample < cc_.rtt_min_us) {
                        cc_.rtt_min_us = rtt_sample;
                    }



                    if (NULLPTR == cc_ops_ && 0 < cc_.snd_cwnd && 0 < srtt_) {
                        const UInt64 cwnd_bytes = static_cast<UInt64>(cc_.snd_cwnd) * peer_mss_;
                        cc_.pacing_rate = (cwnd_bytes * 1000000ull) / srtt_;
                    }



                    if (cc_.pacing_rate != old_rate) {
                        pacing_deadline_ = 0;
                    }
                }
                snd_una_ = ack;
                dup_acks_ = 0;
                fast_retransmit_seq_ = 0;
                last_retx_seq_ = 0;
                last_retx_len_ = 0;




                icsk_retransmits_ = 0;

                tlp_armed_ = false;
                tlp_deadline_ = 0;



                RackDetectLoss(now);

                if (0 < snd_wnd_) {
                    persist_deadline_ = 0;
                    persist_interval_ = persist_base_;
                }
                if (!retrans_queue_.empty()) {
                    ArmRetransmit(now);
                } else if ((TcpState::kFinWait1 == state_ || TcpState::kLastAck == state_ ||
                            TcpState::kClosing == state_) &&
                           snd_una_ == (snd_nxt_ - 1)) {







                    ArmRetransmit(now);
                } else {
                    rto_deadline_ = 0;
                }









                cc_.inflight = PipeInFlightBytes();
                cc_.delivered += acked;



                cc_.delivered_pkts += (0 < popped_pkts) ? popped_pkts : 0;
                cc_.delivered_mstamp = now / 1000;







                if (0 < popped_count) {
                    if (newest_sent_delivered > batch_prior_delivered_) {
                        batch_prior_delivered_ = newest_sent_delivered;
                    }
                    if (newest_sent_delivered_pkts > batch_prior_delivered_pkts_) {
                        batch_prior_delivered_pkts_ = newest_sent_delivered_pkts;
                    }
                    batch_app_limited_ = newest_app_limited;
                }
                last_ack_delayed_ = cc::IsLikelyDelayedAck(
                    acked, popped_count, newest_len, batch_retrans_, prior_sacked_out,
                    ece, (NULLPTR != opts && 0 < opts->sack_count),
                    newest_sent_delivered, cc_.delivered, peer_mss_);







                if (0 != high_seq_ && !SeqLt(snd_una_, high_seq_)) {
                    if (2 == cc_.ca_state) {






                        if (snd_una_ != high_seq_) {
                            EndCwndReduction();
                            SetCaState(0);
                            high_seq_ = 0;

                            rto_pending_ = false;
                            rto_retx_end_ = 0;
                            retrans_stamp_ts_ = 0;
                        }
                    } else if (3 == cc_.ca_state) {













                        const bool hold_reno = (snd_una_ == high_seq_) && !sack_ok_;
                        if (fast_recovery_) {



                            if (TcpMayUndo(opts)) {
                                if (NULLPTR != cc_ops_ && NULLPTR != cc_ops_->undo_cwnd &&
                                    0 != prior_cwnd_) {
                                    cc_.snd_cwnd = cc_ops_->undo_cwnd(&cc_);
                                } else {
                                    cc_.snd_cwnd = prior_cwnd_;
                                }
                                if (prior_ssthresh_ > cc_.snd_ssthresh) {
                                    cc_.snd_ssthresh = prior_ssthresh_;
                                }
                                undo_marker_ = false;
                                episode_undone_ = true;
                            }
                            if (!hold_reno) {
                                fast_recovery_ = false;
                                sack_retx_next_ = 0;
                                undo_retrans_ = -1;
                            }
                        }
                        if (!hold_reno) {



                            SetCaState(0);
                            EndCwndReduction();
                            high_seq_ = 0;

                            rto_pending_ = false;
                            rto_retx_end_ = 0;
                            retrans_stamp_ts_ = 0;
                        }






                    } else if (4 == cc_.ca_state) {
















                        const bool hold_reno = (snd_una_ == high_seq_) && !sack_ok_;
                        if (!hold_reno) {
                            fast_recovery_ = false;
                            sack_retx_next_ = 0;
                            undo_retrans_ = -1;
                            SetCaState(0);
                            high_seq_ = 0;

                            rto_pending_ = false;
                            rto_retx_end_ = 0;
                            retrans_stamp_ts_ = 0;
                        }
                    } else {


                        high_seq_ = 0;

                        rto_pending_ = false;
                        rto_retx_end_ = 0;
                        retrans_stamp_ts_ = 0;
                    }
                }

                if (NULLPTR != cc_ops_) {











                    EmitRateSample(now, acked, rtt_sample, prior_in_flight_bytes, ack);






                    if (cc_.pacing_rate != old_rate) {
                        pacing_deadline_ = 0;
                    }
                } else {




                    cc_.lost = 0;
                    cc_.lost_pkts = 0;
                    if (cc_.snd_cwnd < cc_.snd_ssthresh) {






                        cc_.snd_cwnd += (acked + peer_mss_ - 1) / peer_mss_;
                        if (cc_.snd_cwnd > cc_.snd_ssthresh) {
                            cc_.snd_cwnd = cc_.snd_ssthresh;
                        }
                    } else {





                        cc_.snd_cwnd_cnt += acked;
                        const UInt64 cwnd_bytes = static_cast<UInt64>(cc_.snd_cwnd) * peer_mss_;
                        while (static_cast<UInt64>(cc_.snd_cwnd_cnt) >= cwnd_bytes) {
                            cc_.snd_cwnd_cnt -= static_cast<UInt32>(cwnd_bytes);
                            if (cc_.snd_cwnd < 0x7FFFFFFF) {
                                cc_.snd_cwnd += 1;
                            }
                        }
                    }
                }

















                if (fast_recovery_ && (NULLPTR == cc_ops_ || NULLPTR == cc_ops_->cong_control)) {
                    prr_delivered_ += PktCount(acked, peer_mss_);









                    if (cc_.snd_ssthresh < 0x7FFFFFFFu) {
                        const Int64 prr = static_cast<Int64>(cc_.snd_ssthresh) +
                            static_cast<Int64>(prr_delivered_) - static_cast<Int64>(prr_out_);
                        cc_.snd_cwnd = (prr < 1) ? 1 : static_cast<UInt32>(prr);
                    }







                    bool gaps_remain = false;
                    if (NULLPTR != opts && 0 < opts->sack_count) {






                        const UInt32 ack_base = ack;
                        constexpr UInt64 kWrap = 1ull << 32;
                        auto rot = [ack_base, kWrap = kWrap](UInt32 e) -> UInt64 {
                            return SeqLt(e, ack_base) ? (static_cast<UInt64>(e) + kWrap) : static_cast<UInt64>(e);
                        };
                        UInt64 cursor = static_cast<UInt64>(ack);
                        for (Byte b = 0; b < opts->sack_count; ++b) {
                            const UInt32 raw_left = opts->sack[b][0];
                            const UInt32 raw_right = opts->sack[b][1];
                            if (SeqLt(raw_left, ack_base) && SeqLt(raw_right, ack_base)) {
                                continue;
                            }
                            UInt64 left = rot(raw_left);
                            UInt64 right = rot(raw_right);
                            if (left > right) {
                                left = static_cast<UInt64>(ack_base);
                            }
                            if (cursor < left) {
                                gaps_remain = true;
                                break;
                            }
                            cursor = right;
                        }
                        if (SeqLt(static_cast<UInt32>(cursor), snd_nxt_)) {
                            gaps_remain = true;
                        }
                    } else {


















                        gaps_remain = SeqLt(ack, high_seq_);
                    }
                    if (!gaps_remain) {














                        const bool hold_reno =
                            (snd_una_ == high_seq_) && !sack_ok_;
                        if (hold_reno) {







                        } else {



                            if (TcpMayUndo(opts)) {
                                if (NULLPTR != cc_ops_ && NULLPTR != cc_ops_->undo_cwnd &&
                                    0 != prior_cwnd_) {
                                    cc_.snd_cwnd = cc_ops_->undo_cwnd(&cc_);
                                } else {
                                    cc_.snd_cwnd = prior_cwnd_;
                                }
                                if (prior_ssthresh_ > cc_.snd_ssthresh) {
                                    cc_.snd_ssthresh = prior_ssthresh_;
                                }
                                undo_marker_ = false;
                                episode_undone_ = true;
                            }
                            fast_recovery_ = false;
                            sack_retx_next_ = 0;
                            undo_retrans_ = -1;





                            SetCaState(0);
                            EndCwndReduction();
                            high_seq_ = 0;

                            rto_pending_ = false;
                            rto_retx_end_ = 0;
                            retrans_stamp_ts_ = 0;
                        }
                    } else {
















                        if (SeqLt(sack_retx_next_, ack)) {
                            sack_retx_next_ = ack;
                        }













                        if (NULLPTR == opts || 0 == opts->sack_count) {


















                            cc_.snd_cwnd = cc_.snd_ssthresh;
                            if (!retrans_queue_.empty()) {
                                SentSeg& head = retrans_queue_.front();
                                if (head.sacked < head.len && 0 == head.lost) {
                                    head.lost = 1;
                                    lost_out_pkts_ += head.pkt_count;
                                    PipeReaccountSeg(head, head.sacked, 0, head.is_retrans);
                                }
                            }
                            RetransmitFront(now);
                        } else {
                            RetransmitEarliestMissing(now, opts);
                        }
                    }
                }





















                if (fast_recovery_ && !sack_ok_ && NULLPTR != cc_ops_ &&
                    NULLPTR != cc_ops_->cong_control) {
                    if (!retrans_queue_.empty()) {
                        SentSeg& head = retrans_queue_.front();
                        if (head.sacked < head.len && 0 == head.lost) {
                            head.lost = 1;
                            lost_out_pkts_ += head.pkt_count;
                            PipeReaccountSeg(head, head.sacked, 0, head.is_retrans);
                        }
                    }
                    RetransmitFront(now);
                }








                if (0 < pending_send_.size()) {
                    FlushPendingSend(now);
                }
            } else {






                if (0 < snd_wnd_) {
                    persist_deadline_ = 0;
                    persist_interval_ = persist_base_;
                }
                if (0 < pending_send_.size()) {
                    FlushPendingSend(now);
                }



                if (!ack_not_dup_) {
                    ++dup_acks_;
                }




                RackDetectLoss(now);











                UInt32 dupthresh = 3;
                if (!sack_ok_ && !fast_recovery_ && !retrans_queue_.empty()) {
                    const UInt32 oseg = static_cast<UInt32>(retrans_queue_.size());
                    if (2 <= oseg && oseg < 4) {
                        const UInt32 inflight = snd_nxt_ - snd_una_;
                        const bool no_inject = pending_send_.empty() ||
                            snd_wnd_ <= inflight ||
                            cc_.snd_cwnd * peer_mss_ <= inflight;
                        if (no_inject) {
                            dupthresh = oseg - 1;
                        }
                    }
                }
                if (!fast_recovery_ && dupthresh <= dup_acks_ && !retrans_queue_.empty()) {












                    bool sack_no_gap = (NULLPTR != opts && 0 < opts->sack_count);
                    if (sack_no_gap) {
                        UInt64 cursor = static_cast<UInt64>(snd_una_);
                        for (Byte b = 0; b < opts->sack_count; ++b) {
                            const UInt32 raw_left = opts->sack[b][0];
                            const UInt32 raw_right = opts->sack[b][1];
                            if (SeqLt(raw_right, snd_una_)) {
                                continue;
                            }
                            const UInt64 left = SeqLt(raw_left, snd_una_)
                                ? static_cast<UInt64>(snd_una_) : static_cast<UInt64>(raw_left);
                            const UInt64 right = SeqLt(raw_right, snd_una_)
                                ? static_cast<UInt64>(snd_una_) : static_cast<UInt64>(raw_right);
                            if (cursor < left) {
                                sack_no_gap = false;
                                break;
                            }
                            cursor = right;
                        }
                        if (!SeqLt(static_cast<UInt32>(cursor), snd_nxt_)) {
                            sack_no_gap = false;
                        }
                    }
                    const bool front_recent = (0 < now) &&
                        (now < retrans_queue_.front().sent_at +
                            static_cast<TimePoint>(3ull * srtt_ > 1000 ? 3ull * srtt_ : 1000));
                    if (sack_no_gap && front_recent) {




                        dup_acks_ = 0;
                    } else {








                    prior_cwnd_ = cc_.snd_cwnd;
                    prior_ssthresh_ = cc_.snd_ssthresh;














                    undo_marker_ = true;
                    undo_retrans_ = (retrans_out_pkts_ > 0)
                        ? static_cast<Int32>(retrans_out_pkts_) : -1;



                    if (!retrans_queue_.empty()) {
                        SentSeg& head = retrans_queue_.front();
                        if (head.sacked < head.len && 0 == head.lost) {
                            head.lost = 1;
                            lost_out_pkts_ += head.pkt_count;

                            PipeReaccountSeg(head, head.sacked, 0, head.is_retrans);
                        }
                    }
                    CutCwnd();







                    recover_fs_ = PktCount(snd_nxt_ - snd_una_, peer_mss_);
                    prr_delivered_ = 0;
                    prr_out_ = 0;








                    if (NULLPTR == cc_ops_ || NULLPTR == cc_ops_->ssthresh) {
                        cc_.snd_cwnd = cc_.snd_ssthresh + 3;
                    }
                    SetCaState(3);

                    high_seq_ = snd_nxt_;
                    fast_recovery_ = true;
                    fast_retransmit_seq_ = retrans_queue_.front().seq;
                    sack_retx_next_ = snd_una_;
                    last_retx_seq_ = 0;
                    last_retx_len_ = 0;
                    dup_acks_ = 0;
                    if (dupthresh < 3) {
                        ++er_losses_;
                    }
                    RetransmitEarliestMissing(now, opts);
                    }
                } else if (fast_recovery_) {








                    if (NULLPTR == opts || 0 == opts->sack_count) {









                        if (!ack_not_dup_) {
                            cc_.snd_cwnd += 1;
                        }
                    } else {


















                        bool sack_zero_info = true;
                        {
                            UInt64 cursor = static_cast<UInt64>(snd_una_);
                            for (Byte b = 0; b < opts->sack_count; ++b) {
                                const UInt32 raw_left = opts->sack[b][0];
                                const UInt32 raw_right = opts->sack[b][1];
                                if (SeqLt(raw_right, snd_una_)) {
                                    continue;
                                }
                                const UInt64 left = SeqLt(raw_left, snd_una_)
                                    ? static_cast<UInt64>(snd_una_) : static_cast<UInt64>(raw_left);
                                const UInt64 right = SeqLt(raw_right, snd_una_)
                                    ? static_cast<UInt64>(snd_una_) : static_cast<UInt64>(raw_right);
                                if (cursor < left) {
                                    sack_zero_info = false;
                                    break;
                                }
                                cursor = right;
                            }
                        }
                        if (!sack_zero_info) {
                            RetransmitEarliestMissing(now, opts);
                        }
                    }
                    dup_acks_ = 0;
                }








                if (cc_.delivered_pkts > delivered_pkts_at_entry ||
                    cc_.delivered > delivered_bytes_at_entry) {
                    EmitRateSample(now, 0, 0, prior_in_flight_bytes, ack);
                }
            }
        }

        void TcpConn::PipeAccountSeg(const SentSeg& seg, int sign) noexcept {
            PipeAccountFields(seg.len, seg.sacked, seg.lost, seg.is_retrans, sign);
        }

        void TcpConn::PipeAccountFields(UInt32 len, UInt32 sacked, Byte lost,
                                        Byte is_retrans, int sign) noexcept {










            const UInt32 unsacked = (sacked < len) ? (len - sacked) : 0;
            const UInt32 lost_bytes = (0 != lost) ? unsacked : 0;
            const UInt32 retrans_bytes = (0 != is_retrans) ? unsacked : 0;
            if (sign > 0) {
                pipe_sacked_bytes_ += sacked;
                pipe_lost_bytes_ += lost_bytes;
                pipe_retrans_bytes_ += retrans_bytes;
            } else {
                pipe_sacked_bytes_ = (pipe_sacked_bytes_ >= sacked)
                    ? pipe_sacked_bytes_ - sacked : 0;
                pipe_lost_bytes_ = (pipe_lost_bytes_ >= lost_bytes)
                    ? pipe_lost_bytes_ - lost_bytes : 0;
                pipe_retrans_bytes_ = (pipe_retrans_bytes_ >= retrans_bytes)
                    ? pipe_retrans_bytes_ - retrans_bytes : 0;
            }
        }

        void TcpConn::PipeReaccountSeg(const SentSeg& seg, UInt32 old_sacked,
                                       Byte old_lost, Byte old_is_retrans) noexcept {


            PipeAccountFields(seg.len, old_sacked, old_lost, old_is_retrans, -1);
            PipeAccountFields(seg.len, seg.sacked, seg.lost, seg.is_retrans, +1);
        }

        UInt32 TcpConn::PipeInFlightBytes() const noexcept {












            const UInt32 inflight = snd_nxt_ - snd_una_;
            const UInt32 left_out = pipe_sacked_bytes_ + pipe_lost_bytes_;
            const UInt32 base = (inflight > left_out) ? (inflight - left_out) : 0;
            return base + pipe_retrans_bytes_;
        }

        UInt32 TcpConn::PipeBytes() const noexcept {










            const UInt32 inflight = snd_nxt_ - snd_una_;
            return (inflight > pipe_sacked_bytes_)
                ? (inflight - pipe_sacked_bytes_ + pipe_retrans_bytes_)
                : pipe_retrans_bytes_;
        }

        bool TcpConn::SendData(const Byte* data, UInt32 len, TimePoint now) noexcept {
            std::lock_guard<std::recursive_mutex> scope(syncobj_);
            if (0 == len) {
                return true;
            }



            if (TcpState::kSynSent == state_ || TcpState::kSynRcvd == state_) {
                if (snd_buf_ < pending_send_.size() + len) {
                    return false;
                }
                pending_send_.insert(pending_send_.end(), data, data + len);
                timers_dirty_.store(true, std::memory_order_relaxed);
                return true;
            }



            if (TcpState::kEstablished != state_ && TcpState::kCloseWait != state_) {
                return false;
            }
            const UInt32 inflight = snd_nxt_ - snd_una_;






            MaybeMarkAppLimited(inflight, now);






            const UInt32 payload_cap = Md5Enabled() ? ((peer_mss_ > 20) ? (peer_mss_ - 20) : 0)
                                                    : peer_mss_;

            const UInt64 cwnd_bytes = static_cast<UInt64>(cc_.snd_cwnd) * peer_mss_;
            if (len > payload_cap) {
                if (snd_buf_ < pending_send_.size() + len + inflight) {
                    return false;
                }









                const bool tso_direct = tso_tx_ && pending_send_.empty() &&
                    retrans_queue_.empty() && !fast_recovery_ &&
                    inflight + len <= snd_wnd_ &&
                    inflight + len <= cwnd_bytes &&
                    (0 == cc_.pacing_rate || now >= pacing_deadline_) &&
                    len + 40 <= xtcp::buf::kMaxPoolPayload;
                if (!tso_direct) {




                    pending_send_.insert(pending_send_.end(), data, data + len);
                    timers_dirty_.store(true, std::memory_order_relaxed);



                    if (0 == snd_wnd_ && (0 == persist_deadline_ || now < persist_deadline_)) {
                        persist_deadline_ = now + persist_interval_;
                    }
                    return true;
                }



            }




            UInt32 limit = snd_buf_;
            if (cwnd_bytes < limit) {
                limit = static_cast<UInt32>(cwnd_bytes);
            }
            if (snd_wnd_ < limit) {
                limit = snd_wnd_;
            }








            bool pipe_gated = false;
            if (fast_recovery_) {
                const UInt64 ssthresh_bytes = static_cast<UInt64>(cc_.snd_ssthresh) * peer_mss_;
                pipe_gated = (static_cast<UInt64>(PipeBytes()) + len > ssthresh_bytes);
                limit = (snd_wnd_ < snd_buf_) ? snd_wnd_ : snd_buf_;
            }









            const bool nagle = (!nodelay_ && len < peer_mss_ && inflight >= peer_mss_);
            if (!pending_send_.empty() || inflight + len > limit || pipe_gated || nagle ||
                (0 < cc_.pacing_rate && now < pacing_deadline_)) {
                if (snd_buf_ < pending_send_.size() + len + inflight) {
                    return false;
                }
                pending_send_.insert(pending_send_.end(), data, data + len);
                timers_dirty_.store(true, std::memory_order_relaxed);



                if (0 == snd_wnd_ && (0 == persist_deadline_ || now < persist_deadline_)) {
                    persist_deadline_ = now + persist_interval_;
            timers_dirty_.store(true, std::memory_order_relaxed);
                }
                return true;
            }



            if (snd_buf_ < pending_send_.size() + len + inflight) {
                return false;
            }
            const UInt32 seq = snd_nxt_;
            buf::BufRef packet;
            {
                buf::TxAcquireScope tx_class(&tx_waiter_);
                packet = BuildSegmentPacket(local_, remote_, seq, rcv_nxt_,
                                                    kFlagAck | kFlagPsh |
                                                        (cwr_pending_ ? kFlagCwr : 0), data, len,
                                                    AdvertisedWindow(), rcv_wscale_,
                                                    Md5Key(), Md5KeyLen(), NULLPTR, 0, NULLPTR, ecn_active_);
            }
            if (packet.IsEmpty()) {









                MarkPoolLimited(inflight);
                pending_send_.insert(pending_send_.end(), data, data + len);
                timers_dirty_.store(true, std::memory_order_relaxed);
                return true;
            }
            tx_waiter_.Cancel();
            cwr_pending_ = false;


            const bool pipe_empty = (0 == PipeInFlightBytes());
            snd_nxt_ += len;



            if (fast_recovery_) {
                prr_out_ += PktCount(len, peer_mss_);
            }
            SentSeg seg;
            seg.seq = seq;
            seg.len = len;
            seg.sent_at = now;
            seg.rto = 0;
            seg.sent_delivered = cc_.delivered;
            seg.sent_delivered_pkts = cc_.delivered_pkts;
            seg.pkt_count = PktCount(len, peer_mss_);
            seg.app_limited = (0 != cc_.app_limited) ? 1 : 0;
            seg.data = std::move(packet);


            NotifyTxStart(pipe_empty);












            PipeAccountSeg(seg, +1);
            retrans_queue_.push_back(std::move(seg));
            if (1 == retrans_queue_.size()) {
                ArmRetransmit(now);





                first_outstanding_ = now;
            }






            if (!fast_recovery_ && 0 < srtt_ && 0 == pending_send_.size()) {
                TimePoint tlp = now + static_cast<TimePoint>(2ull * srtt_);
                if (tlp < now + 10000) {
                    tlp = now + 10000;
                }
                if (!tlp_armed_ || tlp < tlp_deadline_) {
                    tlp_deadline_ = tlp;
                }
                tlp_armed_ = true;
                timers_dirty_.store(true, std::memory_order_relaxed);
            }
            if (sink_) {
                sink_(retrans_queue_.back().data.Clone());
            }






                cc_.inflight = PipeInFlightBytes();
            cc_.lsndtime = now / 1000;

            if (0 < cc_.pacing_rate) {
                pacing_deadline_ = now + (static_cast<UInt64>(len) * 1000000ull) / cc_.pacing_rate;
            }
            return true;
        }

        void TcpConn::OnPersistTimer(TimePoint now) noexcept {
            std::lock_guard<std::recursive_mutex> scope(syncobj_);
            if (0 == persist_deadline_ || now < persist_deadline_) {
                return;
            }







            if (TcpState::kEstablished == state_ || TcpState::kCloseWait == state_) {






                Byte probe_byte = 0;
                UInt32 probe_seq = 0;
                bool consume_pending = false;
                if (!retrans_queue_.empty() && !retrans_queue_.front().data.IsEmpty()) {
                    probe_seq = snd_una_;






                    const buf::BufRef& front_data = retrans_queue_.front().data;
                    const UInt32 ip_hdr_len = (6 == remote_.family) ? 40 : 20;
                    const UInt32 tcp_hdr_len =
                        static_cast<UInt32>(front_data.Data()[ip_hdr_len + 12] >> 4) * 4;
                    if (front_data.Len() > ip_hdr_len + tcp_hdr_len) {
                        probe_byte = front_data.Data()[ip_hdr_len + tcp_hdr_len];
                    }
                } else if (!pending_send_.empty()) {






                    probe_seq = snd_nxt_;
                    probe_byte = pending_send_[0];
                    consume_pending = true;
                }
                if (0 != probe_seq || consume_pending) {
                    buf::BufRef packet = BuildSegmentPacket(local_, remote_, probe_seq, rcv_nxt_,
                                                            kFlagAck | kFlagPsh, &probe_byte, 1,
                                                            AdvertisedWindow(), rcv_wscale_,
                                                            Md5Key(), Md5KeyLen(), NULLPTR, 0, NULLPTR, ecn_active_);
                    if (!packet.IsEmpty()) {
                        if (consume_pending) {
                            pending_send_.erase(pending_send_.begin());














                            SentSeg seg;
                            seg.seq = probe_seq;
                            seg.len = 1;
                            seg.sent_at = now;
                            seg.rto = 0;
                            seg.sent_delivered = cc_.delivered;
                            seg.sent_delivered_pkts = cc_.delivered_pkts;
                            seg.pkt_count = PktCount(seg.len, peer_mss_);
                            seg.app_limited = (0 != cc_.app_limited) ? 1 : 0;


                            const bool pipe_empty = (0 == PipeInFlightBytes());
                            seg.data = std::move(packet);
                            NotifyTxStart(pipe_empty);
                            if (sink_) {
                                sink_(seg.data.Clone());
                            }

                            PipeAccountSeg(seg, +1);
                            retrans_queue_.push_back(std::move(seg));
                            if (1 == retrans_queue_.size()) {
                                ArmRetransmit(now);
                                first_outstanding_ = now;
                            }




                            snd_nxt_ += 1;






                cc_.inflight = PipeInFlightBytes();
                        } else {






                            SentSeg& front = retrans_queue_.front();
                            front.sent_delivered = cc_.delivered;
                            front.sent_delivered_pkts = cc_.delivered_pkts;
                            front.pkt_count = PktCount(front.len, peer_mss_);
                            front.app_limited = (0 != cc_.app_limited) ? 1 : 0;
                            const Byte old_is_retrans = front.is_retrans;
                            front.is_retrans = 1;




                            PipeReaccountSeg(front, front.sacked, front.lost,
                                             old_is_retrans);


                            NotifyTxStart(0 == PipeInFlightBytes());
                            if (sink_) {
                                sink_(std::move(packet));
                            }


                            total_retrans_pkts_ += front.pkt_count;
                        }






                        MaybeFinishClose(now);
                    }
                } else {





                    SendSegment(snd_nxt_, rcv_nxt_, AckFlags(), NULLPTR, 0);
                }









                persist_deadline_ = now + persist_interval_;
                timers_dirty_.store(true, std::memory_order_relaxed);




                if (persist_interval_ < kMaxRto) {
                    persist_interval_ *= 2;
                    if (persist_interval_ > kMaxRto) {
                        persist_interval_ = kMaxRto;
                    }
                }
            } else {


                persist_deadline_ = 0;
                timers_dirty_.store(true, std::memory_order_relaxed);
            }
        }

        UInt32 TcpConn::OnPoll(TimePoint now) noexcept {




            std::lock_guard<std::recursive_mutex> scope(syncobj_);
            UInt32 fired = 0;










            if (TcpState::kClosed == state_ || TcpState::kTimeWait == state_) {
                return 0;
            }



            if (0 < user_timeout_us_ && 0 != first_outstanding_ &&
                now >= first_outstanding_ + user_timeout_us_) {
                Transition(TcpState::kClosed);
                NotifyStateChanged();
                timers_dirty_.store(true, std::memory_order_relaxed);
                rto_deadline_ = 0;
                persist_deadline_ = 0;
                ++fired;
                return fired;
            }
            if (0 != ack_deadline_ && ack_deadline_ <= now) {
                if (ack_pending_) {
                    SendSegment(snd_nxt_, rcv_nxt_, AckFlags(), NULLPTR, 0);
                    ack_pending_ = false;
                    ack_count_ = 0;
                    ack_deadline_ = 0;
                    ++fired;
                }
            }
                if (0 != rto_deadline_ && rto_deadline_ <= now) {
                OnRetransmitTimer(now);
                ++fired;
            }






            if (tlp_armed_ && 0 != tlp_deadline_ && tlp_deadline_ <= now &&
                !fast_recovery_ && !retrans_queue_.empty() &&
                (0 == rto_deadline_ || now < rto_deadline_)) {




                SentSeg& tail = retrans_queue_.back();
                if (0 < tail.len && 0 < snd_wnd_) {
                    buf::BufRef copy = tail.data.Clone();
                    if (!copy.IsEmpty() && sink_) {



                        tail.sent_delivered = cc_.delivered;
                        tail.sent_delivered_pkts = cc_.delivered_pkts;
                        tail.pkt_count = PktCount(tail.len, peer_mss_);
                        tail.app_limited = (0 != cc_.app_limited) ? 1 : 0;
                        const Byte old_is_retrans = tail.is_retrans;
                        tail.is_retrans = 1;


                        PipeReaccountSeg(tail, tail.sacked, tail.lost, old_is_retrans);







                        total_retrans_pkts_ += tail.pkt_count;


                        NotifyTxStart(0 == PipeInFlightBytes());
                        sink_(std::move(copy));
                        ++retransmit_count_;
                    }
                }
                tlp_armed_ = false;
                tlp_deadline_ = 0;
                ++fired;
            }
            if (0 != persist_deadline_ && persist_deadline_ <= now) {
                OnPersistTimer(now);
                ++fired;
            }
            if (0 < pending_send_.size()) {
                FlushPendingSend(now);
            }






            if (0 < keepalive_idle_ && TcpState::kEstablished == state_) {
                const UInt64 idle_us = (0 < keepalive_probes_) ? keepalive_intvl_ : keepalive_idle_;
                if (0 == last_rx_ || now - last_rx_ >= idle_us) {
                    if (keepalive_cnt_ <= keepalive_probes_) {
                        Abort();
                        NotifyStateChanged();
                        timers_dirty_.store(true, std::memory_order_relaxed);
                        ++fired;
                    } else {



                        SendSegment(snd_nxt_ - 1, rcv_nxt_, AckFlags(), NULLPTR, 0);
                        ++keepalive_probes_;
                        last_rx_ = now;
                        timers_dirty_.store(true, std::memory_order_relaxed);
                        ++fired;
                    }
                }
            }






            if (TcpState::kEstablished == state_ && 0 != mtu_probe_deadline_ &&
                mtu_probe_deadline_ <= now &&
                0 != orig_peer_mss_ && peer_mss_ < orig_peer_mss_) {




                UInt32 restored = orig_peer_mss_;
                if (0 < user_mss_ && user_mss_ < restored) {
                    restored = user_mss_;
                }
                peer_mss_ = static_cast<UInt16>(restored);
                cc_.mss = peer_mss_;
                mtu_probe_deadline_ = 0;
                timers_dirty_.store(true, std::memory_order_relaxed);
                ++fired;
            }


            if (TcpState::kFinWait2 == state_ && 0 != finwait2_deadline_ &&
                finwait2_deadline_ <= now) {
                Transition(TcpState::kClosed);
                NotifyStateChanged();
                timers_dirty_.store(true, std::memory_order_relaxed);
                ++fired;
            }




            const bool closing = (TcpState::kClosed == state_ || TcpState::kLastAck == state_ ||
                                  TcpState::kFinWait2 == state_ || TcpState::kTimeWait == state_);
            if (0 == ack_deadline_ && 0 == rto_deadline_ && 0 == persist_deadline_ &&
                0 == tlp_deadline_ && 0 == pending_send_.size() && 0 == keepalive_idle_ &&
                0 == mtu_probe_deadline_ && !closing) {
                timers_dirty_.store(false, std::memory_order_relaxed);
            }
            return fired;
        }

        void TcpConn::Flush(TimePoint now) noexcept {


            if (0 < pending_send_.size()) {
                FlushPendingSend(now);
            }


            (void)now;
        }

        void TcpConn::FlushPendingSend(TimePoint now) noexcept {
            if (pending_send_.empty() || (TcpState::kEstablished != state_ && TcpState::kCloseWait != state_)) {
                tx_waiter_.Cancel();
                return;
            }
            struct BurstGuard {
                buf::TxWaiter& waiter;
                ~BurstGuard() noexcept { waiter.ReleaseUnused(); }
            } burst_guard{tx_waiter_};
            std::vector<Byte> data;
            data.swap(pending_send_);
            for (UInt32 off = 0; off < data.size();) {




                if (0 < cc_.pacing_rate && now < pacing_deadline_) {
                    pending_send_.assign(data.begin() + off, data.end());
                    return;
                }
                UInt32 n = static_cast<UInt32>(data.size() - off);
                const UInt64 cwnd = static_cast<UInt64>(cc_.snd_cwnd) * peer_mss_;
                UInt32 limit = snd_buf_;
                if (cwnd < limit) {
                    limit = static_cast<UInt32>(cwnd);
                }
                if (snd_wnd_ < limit) {
                    limit = snd_wnd_;
                }
                if (fast_recovery_) {





                    const UInt64 ssthresh_bytes = static_cast<UInt64>(cc_.snd_ssthresh) * peer_mss_;
                    const UInt64 pipe = PipeBytes();
                    if (pipe >= ssthresh_bytes) {
                        pending_send_.assign(data.begin() + off, data.end());
                        return;
                    }
                    limit = (snd_wnd_ < snd_buf_) ? snd_wnd_ : snd_buf_;
                    if (n > ssthresh_bytes - pipe) {
                        n = static_cast<UInt32>(ssthresh_bytes - pipe);
                    }
                }
            const UInt32 inflight = snd_nxt_ - snd_una_;
                if (limit <= inflight) {

                    pending_send_.assign(data.begin() + off, data.end());






                    if (0 == snd_wnd_ && 0 == persist_deadline_) {











                        persist_deadline_ = now + persist_interval_;
                        timers_dirty_.store(true, std::memory_order_relaxed);
                    }
                    return;
                }
                if (n > limit - inflight) {
                    n = limit - inflight;
                }



                if (n > peer_mss_) {
                    n = peer_mss_;
                }
                if (Md5Enabled()) {



                    const UInt32 md5_cap = (peer_mss_ > 20) ? (peer_mss_ - 20) : 0;
                    if (n > md5_cap) {
                        n = md5_cap;
                    }
                }







                const UInt32 seq = snd_nxt_;




                const UInt16 data_flags = kFlagAck |
                    ((off + n == data.size()) ? kFlagPsh : 0) |
                    (cwr_pending_ ? kFlagCwr : 0);
                buf::BufRef packet;
                {
                    buf::TxAcquireScope tx_class(&tx_waiter_);
                    packet = BuildSegmentPacket(local_, remote_, seq, rcv_nxt_,
                                                        data_flags, data.data() + off, n,
                                                        AdvertisedWindow(), rcv_wscale_,
                                                        Md5Key(), Md5KeyLen(), NULLPTR, 0, NULLPTR, ecn_active_);
                }
                if (packet.IsEmpty()) {
                    MarkPoolLimited(inflight);
                    pending_send_.insert(pending_send_.begin(), data.begin() + off, data.end());
                    return;
                }
                cwr_pending_ = false;


            const bool pipe_empty = (0 == PipeInFlightBytes());


                if (fast_recovery_) {
                    prr_out_ += PktCount(n, peer_mss_);
                }
                snd_nxt_ += n;
                SentSeg seg;
                seg.seq = seq;
                seg.len = n;
                seg.sent_at = now;
                seg.rto = 0;
                seg.sent_delivered = cc_.delivered;
                seg.sent_delivered_pkts = cc_.delivered_pkts;
                seg.pkt_count = PktCount(n, peer_mss_);
                seg.app_limited = (0 != cc_.app_limited) ? 1 : 0;
                seg.data = std::move(packet);
                NotifyTxStart(pipe_empty);





                PipeAccountSeg(seg, +1);
                retrans_queue_.push_back(std::move(seg));
                if (1 == retrans_queue_.size()) {
                    ArmRetransmit(now);
                    first_outstanding_ = now;
                }
                if (sink_) {
                    sink_(retrans_queue_.back().data.Clone());
                }






                cc_.inflight = PipeInFlightBytes();
                cc_.lsndtime = now / 1000;
                if (0 < cc_.pacing_rate) {
                    pacing_deadline_ = now + (static_cast<UInt64>(n) * 1000000ull) / cc_.pacing_rate;
                }
                off += n;
            }



            if (pending_send_.empty()) tx_waiter_.Cancel();
            MaybeFinishClose(now);
        }

        void TcpConn::MaybeFinishClose(TimePoint now) noexcept {
            if (!close_pending_ || !pending_send_.empty()) {
                return;
            }


            if (TcpState::kEstablished == state_ || TcpState::kSynRcvd == state_) {
                close_pending_ = false;
                SendSegment(snd_nxt_, rcv_nxt_, kFlagFin | kFlagAck, NULLPTR, 0);
                ++snd_nxt_;
                Transition(TcpState::kFinWait1);
                ArmRetransmit(now);
            } else if (TcpState::kCloseWait == state_) {
                close_pending_ = false;
                SendSegment(snd_nxt_, rcv_nxt_, kFlagFin | kFlagAck, NULLPTR, 0);
                ++snd_nxt_;
                Transition(TcpState::kLastAck);
                ArmRetransmit(now);
            }


        }

        void TcpConn::NotifyStateChanged() noexcept {
            if (state_change_cb_) {
                state_change_cb_(state_);
            }
        }

        TcpConn::ConnCheckpoint TcpConn::MakeCheckpoint() const noexcept {







            std::lock_guard<std::recursive_mutex> scope(syncobj_);
            ConnCheckpoint ckpt;
            ckpt.state = state_;
            ckpt.snd_una = snd_una_;
            ckpt.snd_nxt = snd_nxt_;
            ckpt.rcv_nxt = rcv_nxt_;
            ckpt.snd_wnd = snd_wnd_;
            ckpt.window = window_;
            ckpt.rcv_wnd = rcv_wnd_;
            ckpt.rcv_wscale = rcv_wscale_;
            ckpt.snd_wscale = snd_wscale_;
            ckpt.rto = rto_;
            ckpt.srtt = srtt_;
            ckpt.rttvar = rttvar_;







            ckpt.pending_send = pending_send_;
            ckpt.retrans_queue.clear();
            for (const SentSeg& s : retrans_queue_) {
                SentSeg c;
                c.seq = s.seq;
                c.len = s.len;
                c.sent_at = s.sent_at;
                c.rto = s.rto;
                c.retries = s.retries;
                c.sacked = s.sacked;
                c.pkt_count = s.pkt_count;
                c.lost = s.lost;



                c.is_retrans = s.is_retrans;
                c.retrans_out_retired = s.retrans_out_retired;
                c.data = const_cast<buf::BufRef&>(s.data).Clone();
                ckpt.retrans_queue.push_back(std::move(c));
            }
            return ckpt;
        }

        void TcpConn::ApplyCheckpoint(const ConnCheckpoint& ckpt) noexcept {




            std::lock_guard<std::recursive_mutex> scope(syncobj_);
            state_ = ckpt.state;
            snd_una_ = ckpt.snd_una;
            snd_nxt_ = ckpt.snd_nxt;
            rcv_nxt_ = ckpt.rcv_nxt;
            snd_wnd_ = ckpt.snd_wnd;
            window_ = ckpt.window;
            rcv_wnd_ = ckpt.rcv_wnd;
            rcv_wscale_ = ckpt.rcv_wscale;
            snd_wscale_ = ckpt.snd_wscale;
            rto_ = ckpt.rto;
            srtt_ = ckpt.srtt;
            rttvar_ = ckpt.rttvar;






            ooo_.clear();
            ooo_bytes_ = 0;




            cc_.delivered = 0;
            cc_.delivered_pkts = 0;
            cc_.delivered_mstamp = 0;
            cc_.app_limited = 0;
            cc_.lost = 0;






            cc_.lost_pkts = 0;
            last_rate_sample_ = 0;
            last_delivered_ = 0;
            last_delivered_pkts_ = 0;
            batch_prior_delivered_ = 0;
            batch_prior_delivered_pkts_ = 0;
            lost_out_pkts_ = 0;
            retrans_out_pkts_ = 0;



            total_retrans_pkts_ = 0;
            dsack_dups_ = 0;
            max_window_ = (0 < snd_wnd_) ? snd_wnd_ : kDefaultWindow;







            ack_pending_ = false;
            ack_count_ = 0;
            ack_deadline_ = 0;
            quickack_ = false;
            cwr_pending_ = false;
            ecn_ce_seen_ = false;
            ecn_reduce_at_ = 0;
            dsack_pending_ = false;
            dsack_left_ = 0;
            dsack_right_ = 0;
            dupack_count_ = 0;
            dupack_deadline_ = 0;
            challenge_count_ = 0;
            challenge_deadline_ = 0;
            ack_not_dup_ = false;









            fast_recovery_ = false;
            sack_retx_next_ = 0;
            high_seq_ = 0;
            prior_cwnd_ = 0;
            prior_ssthresh_ = 0;
            undo_marker_ = false;
            undo_retrans_ = -1;
            episode_undone_ = true;
            rto_pending_ = false;
            rto_ts_val_ = 0;
            retrans_stamp_ts_ = 0;
            rto_retx_end_ = 0;
            icsk_retransmits_ = 0;
            cc_.ca_state = 0;
            cc_.prior_cwnd = 0;
            cc_.prior_ssthresh = 0;
            cc_.packet_conservation = 0;









            cc_.snd_cwnd = 10;
            cc_.snd_ssthresh = 0x7FFFFFFF;
            cc_.snd_cwnd_cnt = 0;
            cc_.pacing_rate = 0;
            recover_fs_ = 0;
            prr_delivered_ = 0;
            prr_out_ = 0;
            dup_acks_ = 0;
            fast_retransmit_seq_ = 0;
            pacing_deadline_ = 0;
            if (NULLPTR != cc_ops_ && NULLPTR != cc_ops_->init) {





                cc_ops_->init(&cc_);
            }
            batch_app_limited_ = 0;
            batch_retrans_ = false;
            last_ack_delayed_ = false;
            pending_send_ = ckpt.pending_send;
            retrans_queue_.clear();


            pipe_sacked_bytes_ = 0;
            pipe_lost_bytes_ = 0;
            pipe_retrans_bytes_ = 0;
            for (const SentSeg& s : ckpt.retrans_queue) {
                SentSeg c;
                c.seq = s.seq;
                c.len = s.len;
                c.sent_at = s.sent_at;
                c.rto = s.rto;
                c.retries = s.retries;
                c.sacked = s.sacked;
                c.pkt_count = s.pkt_count;
                c.lost = s.lost;





                c.is_retrans = s.is_retrans;
                c.retrans_out_retired = s.retrans_out_retired;









                c.app_limited = 0;
                c.data = const_cast<buf::BufRef&>(s.data).Clone();






                if (0 != c.is_retrans && 0 == c.retrans_out_retired) {
                    retrans_out_pkts_ += c.pkt_count;
                }
                if (0 != c.lost) {
                    lost_out_pkts_ += c.pkt_count;
                }


                PipeAccountSeg(c, +1);
                retrans_queue_.push_back(std::move(c));
            }
            if (0 < retrans_queue_.size()) {


                ArmRetransmit(NowUs());
            } else if (0 < pending_send_.size()) {

                if (0 == snd_wnd_ && 0 == persist_deadline_) {
                    persist_deadline_ = NowUs() + persist_interval_;
                }
                timers_dirty_.store(true, std::memory_order_relaxed);
            }




            if (TcpState::kFinWait2 == state_) {
                finwait2_deadline_ = NowUs() + finwait2_timeout_;
                timers_dirty_.store(true, std::memory_order_relaxed);
            } else if (TcpState::kTimeWait == state_) {
                EnterTimeWait(NowUs());









                timers_dirty_.store(true, std::memory_order_relaxed);
            }
        }

        void TcpConn::SendChallengeAck() noexcept {




            static constexpr UInt64 kChallengeAckWindowUs = 1000000;
            static constexpr UInt32 kChallengeAckLimit = 8;
            const TimePoint now = NowUs();
            if (now >= challenge_deadline_) {
                challenge_deadline_ = now + kChallengeAckWindowUs;
                challenge_count_ = 0;
            }
            if (challenge_count_ >= kChallengeAckLimit) {
                return;
            }
            ++challenge_count_;


            SendSegment(snd_nxt_ - 1, rcv_nxt_, AckFlags(), NULLPTR, 0);
        }

        void TcpConn::SendDupAck() noexcept {








            static constexpr UInt64 kDupAckWindowUs = 1000000;
            static constexpr UInt32 kDupAckLimit = 100;
            const TimePoint now = NowUs();
            if (now >= dupack_deadline_) {
                dupack_deadline_ = now + kDupAckWindowUs;
                dupack_count_ = 0;
            }
            if (dupack_count_ >= kDupAckLimit) {
                return;
            }
            ++dupack_count_;
            SendSegment(snd_nxt_, rcv_nxt_, AckFlags(), NULLPTR, 0);
        }

        void TcpConn::SendAck() noexcept {
            SendSegment(snd_nxt_, rcv_nxt_, AckFlags(), NULLPTR, 0);
        }

        void TcpConn::SendSyn() noexcept {
            std::lock_guard<std::recursive_mutex> scope(syncobj_);







            const bool syn_ts = ts_enabled_ && 0 == Md5KeyLen();
            syn_ts_offered_ = syn_ts;
            const UInt32 ts_val = syn_ts ? static_cast<UInt32>((NowUs() / 1000) & 0xFFFFFFFF) : 0;
            SendSegmentPacket(local_, remote_, iss_, 0,
                              kFlagSyn | (ecn_requested_ ? (kFlagEce | kFlagCwr) : 0),
                              NULLPTR, 0,
                              static_cast<UInt16>(window_ >> kWindowScaleOffer), sink_,
                              kWindowScaleOffer, Md5Key(), Md5KeyLen(), NULLPTR, 0, NULLPTR, false,
                              syn_ts, ts_val, 0, no_sack_permitted_);
            ArmRetransmit(NowUs());
        }

        bool TcpConn::SendSynWithData(const Byte* data, UInt32 len) noexcept {
            std::lock_guard<std::recursive_mutex> scope(syncobj_);
            if (TcpState::kSynSent != state_) {
                return false;
            }






            if (0 == len || NULLPTR == data) {
                const bool syn_ts = ts_enabled_ && 0 == Md5KeyLen();
                syn_ts_offered_ = syn_ts;
                const UInt32 ts_val = syn_ts ? static_cast<UInt32>((NowUs() / 1000) & 0xFFFFFFFF) : 0;
                SendSegmentPacket(local_, remote_, iss_, 0,
                                  kFlagSyn | (ecn_requested_ ? (kFlagEce | kFlagCwr) : 0),
                                  NULLPTR, 0,
                                  static_cast<UInt16>(window_ >> kWindowScaleOffer), sink_,
                                  kWindowScaleOffer, Md5Key(), Md5KeyLen(), NULLPTR, 0, NULLPTR, false,
                                  syn_ts, ts_val, 0, no_sack_permitted_);
                snd_nxt_ = iss_ + 1;
                ArmRetransmit(NowUs());
                return true;
            }
            tfo_syn_data_.assign(data, data + len);



            syn_ts_offered_ = false;
            if (has_tfo_cookie_) {



                const bool pipe_empty = (0 == PipeInFlightBytes());






                snd_nxt_ = iss_ + 1 + len;
                NotifyTxStart(pipe_empty);
                SendSegmentPacket(local_, remote_, iss_, 0,
                                  kFlagSyn | (ecn_requested_ ? (kFlagEce | kFlagCwr) : 0),
                                  data, len,
                                  static_cast<UInt16>(window_ >> kWindowScaleOffer), sink_, kWindowScaleOffer,
                                  Md5Key(), Md5KeyLen(), NULLPTR, 0, tfo_cookie_, false, false, 0, 0,
                                  no_sack_permitted_);
            } else {










                snd_nxt_ = iss_ + 1;
                pending_send_.insert(pending_send_.end(), data, data + len);
                timers_dirty_.store(true, std::memory_order_relaxed);
                SendSegmentPacket(local_, remote_, iss_, 0,
                                  kFlagSyn | (ecn_requested_ ? (kFlagEce | kFlagCwr) : 0),
                                  NULLPTR, 0,
                                  static_cast<UInt16>(window_ >> kWindowScaleOffer), sink_,
                                  kWindowScaleOffer, Md5Key(), Md5KeyLen(), NULLPTR, 0, NULLPTR,
                                  false, false, 0, 0, no_sack_permitted_);
            }
            ArmRetransmit(NowUs());
            return true;
        }

        void TcpConn::SendSynAck() noexcept {
            std::lock_guard<std::recursive_mutex> scope(syncobj_);




            Byte cookie[8];
            UInt32 bound[4];
            TfoBoundAddr(bound);
            tfo_.Generate(bound, cookie);
            const bool syn_ts = ts_enabled_ && 0 == Md5KeyLen();
            syn_ts_offered_ = syn_ts;
            const UInt32 ts_val = syn_ts ? static_cast<UInt32>((NowUs() / 1000) & 0xFFFFFFFF) : 0;
            SendSegmentPacket(local_, remote_, iss_, rcv_nxt_,
                              kFlagSyn | kFlagAck | (ecn_requested_ ? kFlagEce : 0),
                              NULLPTR, 0, AdvertisedWindow(), sink_, rcv_wscale_,
                              Md5Key(), Md5KeyLen(), NULLPTR, 0, cookie, false,
                              syn_ts, ts_val, 0, !sack_ok_);
            ArmRetransmit(NowUs());
        }

        void TcpConn::ArmWindowUpdateAck(TimePoint now) noexcept {
            ack_pending_ = true;
            ack_count_ = 1;
            if (0 == ack_deadline_) {
                ack_deadline_ = now + kDelayedAckMs * 1000;
                timers_dirty_.store(true, std::memory_order_relaxed);
            }
        }

        void TcpConn::AcceptEarlyData(const Byte* data, UInt32 len) noexcept {
            std::lock_guard<std::recursive_mutex> scope(syncobj_);
            if (TcpState::kSynRcvd != state_ || 0 == len || NULLPTR == data) {
                return;
            }
            const UInt32 prev = rcv_nxt_;
            rcv_nxt_ += len;
            if (recv_cb_ && !recv_cb_(data, len)) {
                rcv_nxt_ = prev;
            rcv_blocked_ = true;
                return;
            }
        }

        buf::BufRef TcpConn::BuildSynAckPacket(const Endpoint& local, const Endpoint& remote,
                                               UInt32 cookie, UInt32 ack, Byte wscale,
                                               const Byte* md5_key, UInt32 md5_key_len) noexcept {



            return BuildSegmentPacket(local, remote, cookie, ack,
                                      kFlagSyn | kFlagAck, NULLPTR, 0,
                                      static_cast<UInt16>(kDefaultWindow >> wscale),
                                      wscale, md5_key, md5_key_len);
        }

        void TcpConn::Close(TimePoint now) noexcept {
            std::lock_guard<std::recursive_mutex> scope(syncobj_);
            (void)now;


            if (TcpState::kSynSent == state_) {
                pending_send_.clear();
                Transition(TcpState::kClosed);
                NotifyStateChanged();
                return;
            }
            switch (state_) {
            case TcpState::kSynRcvd:





                pending_send_.clear();
                SendSegment(snd_nxt_, rcv_nxt_, kFlagRst | kFlagAck, NULLPTR, 0);
                Transition(TcpState::kClosed);
                NotifyStateChanged();
                break;
            case TcpState::kEstablished:



                if (0 < pending_send_.size()) {
                    FlushPendingSend(NowUs());
                }





                if (0 == pending_send_.size()) {
                    SendSegment(snd_nxt_, rcv_nxt_, kFlagFin | kFlagAck, NULLPTR, 0);
                    ++snd_nxt_;
                    Transition(TcpState::kFinWait1);


                    ArmRetransmit(NowUs());
                } else {
                    close_pending_ = true;
                    if (0 == snd_wnd_ &&
                        (0 == persist_deadline_ || NowUs() < persist_deadline_)) {


                        persist_deadline_ = NowUs() + persist_interval_;
                    }
                    timers_dirty_.store(true, std::memory_order_relaxed);
                }
                break;
            case TcpState::kCloseWait:
                if (0 == pending_send_.size()) {
                    SendSegment(snd_nxt_, rcv_nxt_, kFlagFin | kFlagAck, NULLPTR, 0);
                    ++snd_nxt_;
                    Transition(TcpState::kLastAck);
                    ArmRetransmit(NowUs());
                } else {


                    close_pending_ = true;
                    if (0 == snd_wnd_ &&
                        (0 == persist_deadline_ || NowUs() < persist_deadline_)) {
                        persist_deadline_ = NowUs() + persist_interval_;
                    }
                    timers_dirty_.store(true, std::memory_order_relaxed);
                }
                break;
            default:
                break;
            }
        }

        void TcpConn::Abort() noexcept {
            std::lock_guard<std::recursive_mutex> scope(syncobj_);




            if (TcpState::kClosed == state_ || TcpState::kTimeWait == state_ ||
                TcpState::kListen == state_) {
                return;
            }
            pending_send_.clear();
            SendSegment(snd_nxt_, rcv_nxt_, kFlagRst | kFlagAck, NULLPTR, 0);
            Transition(TcpState::kClosed);
        }

        void TcpConn::OnSegment(const Byte* data, UInt32 len, TimePoint now) noexcept {
            std::lock_guard<std::recursive_mutex> scope(syncobj_);
            TcpHdr hdr;
            if (!ParseTcp(data, len, hdr)) {
                return;
            }

            if (Md5Enabled() && !VerifyMd5Segment(Md5Key(), Md5KeyLen(), local_, remote_,
                                                  const_cast<Byte*>(data), len)) {
                return;
            }






            if (hdr.IsCwr()) {
                ecn_ce_seen_ = false;
            }






            const Byte* payload = data + hdr.payload_off;
            const UInt32 payload_len = len - hdr.payload_off;
















            TcpOpts opts;
            const bool opts_parsed = ParseTcpOpts(data, len, hdr.hdr_len, opts);
            if (timestamps_ok_ && (0 < payload_len || hdr.IsFin()) && opts_parsed && opts.has_timestamp) {
                const bool paws_state = TcpState::kEstablished == state_ ||
                    TcpState::kFinWait1 == state_ || TcpState::kFinWait2 == state_ ||
                    TcpState::kClosing == state_ || TcpState::kCloseWait == state_ ||
                    TcpState::kLastAck == state_;
                if (paws_state && SeqLt(opts.ts_val, ts_recent_) &&
                    kPawsMaxIdleMs > static_cast<UInt32>((now / 1000) - ts_recent_stamp_)) {
                    return;
                }



                if (paws_state && hdr.seq == rcv_nxt_ && !hdr.IsRst() && !hdr.IsSyn()) {
                    ts_recent_ = opts.ts_val;
                    ts_recent_stamp_ = static_cast<UInt32>((now / 1000) & 0xFFFFFFFF);
                }
            }







            if (hdr.IsRst() && TcpState::kEstablished != state_ &&
                TcpState::kSynSent != state_ && TcpState::kSynRcvd != state_ &&
                TcpState::kTimeWait != state_) {
                switch (state_) {
                case TcpState::kFinWait1:
                case TcpState::kFinWait2:
                case TcpState::kClosing:
                case TcpState::kCloseWait:
                case TcpState::kLastAck: {
                    const bool valid = (hdr.seq == rcv_nxt_) ||
                        (SeqLt(rcv_nxt_, hdr.seq) && SeqLt(hdr.seq, rcv_nxt_ + rcv_wnd_));
                    if (valid) {
                        Transition(TcpState::kClosed);
                    } else {
                        SendChallengeAck();
                    }
                    return;
                }
                default:



                    break;
                }
            }

            switch (state_) {
            case TcpState::kSynSent: {


                if (hdr.IsAck() &&
                    (SeqLt(hdr.ack, iss_ + 1) || SeqLt(snd_nxt_, hdr.ack))) {






                    return;
                }








                if (hdr.IsRst()) {
                    if (hdr.IsAck() && !SeqLt(hdr.ack, iss_ + 1) && !SeqLt(snd_nxt_, hdr.ack)) {
                        Transition(TcpState::kClosed);
                    }
                    return;
                }
                if (hdr.IsSyn()) {
                    irs_ = hdr.seq;
                    rcv_nxt_ = irs_ + 1;

                    TcpOpts opts_this;
                    if (ParseTcpOpts(data, len, hdr.hdr_len, opts_this)) {
                        if (opts_this.has_wscale) {
                            snd_wscale_ = opts_this.wscale;
                        }


                        rcv_wscale_ = opts_this.has_wscale ? kWindowScaleOffer : 0;
                        if (opts_this.has_mss) {
                            SetPeerMss(opts_this.mss);
                        } else {


                            SetPeerMss(536);
                        }





                        if (opts.has_sack) {
                            peer_syn_sack_ = true;
                            sack_ok_ = !no_sack_permitted_;
                        }




                        timestamps_ok_ = opts.has_timestamp && syn_ts_offered_;






                        if (opts.has_timestamp) {
                            ts_recent_ = opts.ts_val;
                            ts_recent_stamp_ = static_cast<UInt32>((now / 1000) & 0xFFFFFFFF);
                        }


                        if (opts.has_tfo) {
                            SetTfoCookie(opts.tfo_cookie);
                        }
                    } else {








                        SetPeerMss(536);
                    }
                    snd_wnd_ = static_cast<UInt32>(hdr.window) << snd_wscale_;




                    max_window_ = snd_wnd_;
                    snd_wl1_ = hdr.ack;
                    snd_wl2_ = hdr.seq;
                    cc_.snd_wnd = snd_wnd_;

                    ecn_active_ = ecn_requested_ && hdr.IsEce();
                    if (hdr.IsAck()) {




                        last_rx_ = now;
                        keepalive_probes_ = 0;
                        SendSegment(iss_ + 1, rcv_nxt_, kFlagAck | (ecn_active_ ? kFlagEce : 0), NULLPTR, 0);
                        Transition(TcpState::kEstablished);
                        syn_retry_count_ = 0;
                        rto_deadline_ = 0;









                        if (SeqLt(hdr.ack, snd_nxt_) && !tfo_syn_data_.empty()) {
                            const UInt32 off = hdr.ack - (iss_ + 1);
                            const UInt32 n = snd_nxt_ - hdr.ack;
                            buf::BufRef pkt = BuildSegmentPacket(
                                local_, remote_, hdr.ack, rcv_nxt_,
                                kFlagAck | kFlagPsh,
                                tfo_syn_data_.data() + off, n,
                                AdvertisedWindow(), rcv_wscale_,
                                Md5Key(), Md5KeyLen(), NULLPTR, 0, NULLPTR, ecn_active_);
                            if (!pkt.IsEmpty()) {
                                SentSeg seg;
                                seg.seq = hdr.ack;
                                seg.len = n;
                                seg.sent_at = now;
                                seg.rto = 0;
                                seg.sent_delivered = cc_.delivered;
                                seg.sent_delivered_pkts = cc_.delivered_pkts;
                                seg.pkt_count = PktCount(seg.len, peer_mss_);
                                seg.app_limited = (0 != cc_.app_limited) ? 1 : 0;
                                seg.is_retrans = 1;
                                seg.data = std::move(pkt);











                                if (sink_) {



                                    const bool pipe_empty = (0 == PipeInFlightBytes());

                                    PipeAccountSeg(seg, +1);
                                    retrans_queue_.push_front(std::move(seg));
                                    NotifyTxStart(pipe_empty);





                                    retrans_out_pkts_ += retrans_queue_.front().pkt_count;



                                    if (undo_retrans_ < 0) {
                                        undo_retrans_ = 0;
                                    }
                                    undo_retrans_ += static_cast<Int32>(
                                        retrans_queue_.front().pkt_count);
                                    sink_(retrans_queue_.front().data.Clone());




                                    ++retransmit_count_;



                                    total_retrans_pkts_ +=
                                        retrans_queue_.front().pkt_count;
                                } else {

                                    PipeAccountSeg(seg, +1);
                                    retrans_queue_.push_front(std::move(seg));
                                }
                                ArmRetransmit(now);
                            }
                        }
                        FlushPendingSend(now);
                    } else {

                        SendSegment(iss_, rcv_nxt_, kFlagSyn | kFlagAck | (ecn_requested_ ? kFlagEce : 0), NULLPTR, 0);
                        Transition(TcpState::kSynRcvd);
                    }
                }
                break;
            }
            case TcpState::kSynRcvd: {
                if (hdr.IsRst()) {





                    const bool valid = (hdr.seq == rcv_nxt_) ||
                        (SeqLt(rcv_nxt_, hdr.seq) && SeqLt(hdr.seq, rcv_nxt_ + rcv_wnd_));
                    if (valid) {
                        Transition(TcpState::kClosed);
                    } else {
                        SendChallengeAck();
                    }
                    break;
                }
                if (hdr.IsSyn() && !hdr.IsAck()) {










                    if (payload_len > 0 && hdr.seq == (rcv_nxt_ - 1)) {
                    TcpOpts opts_this;
                    const bool tfo_gate =
                        payload_len <= kTfoMaxEarlyData &&
                        ParseTcpOpts(data, len, hdr.hdr_len, opts_this) &&
                        opts_this.has_tfo && VerifyTfoCookie(opts_this.tfo_cookie);

                        if (tfo_gate && recv_cb_) {
                            const UInt32 prev = rcv_nxt_;
                            rcv_nxt_ += payload_len;
                            if (!recv_cb_(payload, payload_len)) {
                                rcv_nxt_ = prev;
                            rcv_blocked_ = true;
                            }
                        }
                    }
                    if (hdr.seq == irs_) {









                        SendSynAck();
                    }
                    break;
                }
                if (hdr.IsAck() && hdr.ack == snd_nxt_) {
                    snd_wnd_ = static_cast<UInt32>(hdr.window) << snd_wscale_;

                    max_window_ = snd_wnd_;
                    snd_wl1_ = hdr.ack;
                    snd_wl2_ = hdr.seq;
                    cc_.snd_wnd = snd_wnd_;





                    ecn_active_ = ecn_requested_;





                    {
                    TcpOpts opts_this;
                    if (ParseTcpOpts(data, len, hdr.hdr_len, opts_this) && opts_this.has_sack) {
                        peer_syn_sack_ = true;
                        sack_ok_ = !no_sack_permitted_;
                    }
                    }



                    timestamps_ok_ = peer_ts_offered_ && syn_ts_offered_;






                    if (peer_ts_offered_) {
                        TcpOpts ts_anchor;
                        if (ParseTcpOpts(data, len, hdr.hdr_len, ts_anchor) && ts_anchor.has_timestamp) {
                            ts_recent_ = ts_anchor.ts_val;
                            ts_recent_stamp_ = static_cast<UInt32>((now / 1000) & 0xFFFFFFFF);
                        }
                    }



                    last_rx_ = now;
                    keepalive_probes_ = 0;
                    Transition(TcpState::kEstablished);
                    syn_retry_count_ = 0;
                    rto_deadline_ = 0;
                    FlushPendingSend(now);


                    if (payload_len > 0 && hdr.seq == rcv_nxt_) {
                        const UInt32 prev = rcv_nxt_;
                        rcv_nxt_ += payload_len;
                        if (recv_cb_ && !recv_cb_(payload, payload_len)) {
                            rcv_nxt_ = prev;
                            rcv_blocked_ = true;
                            break;
                        }
                        if (rcv_blocked_) {
                            ArmWindowUpdateAck(now);
                        }
                        rcv_blocked_ = false;
                        if (quickack_) {





                            SendSegment(snd_nxt_, rcv_nxt_, AckFlags(), NULLPTR, 0);
                            quickack_ = false;
                            ack_pending_ = false;
                            ack_count_ = 0;
                            ack_deadline_ = 0;
                        } else {
                            ack_pending_ = true;
                            ack_count_ = 1;
                            if (0 == ack_deadline_) {
                                ack_deadline_ = now + kDelayedAckMs * 1000;
                                timers_dirty_.store(true, std::memory_order_relaxed);
                            }
                        }
                    }
                }
                break;
            }
            case TcpState::kEstablished: {
                if (hdr.IsRst()) {


                    const bool valid = (hdr.seq == rcv_nxt_) ||
                        (SeqLt(rcv_nxt_, hdr.seq) && SeqLt(hdr.seq, rcv_nxt_ + rcv_wnd_));
                    if (valid) {
                        Transition(TcpState::kClosed);
                    } else {
                        SendChallengeAck();
                    }
                    break;
                }
                if (hdr.IsSyn()) {






                    if (hdr.IsAck() && !SeqLt(hdr.ack, snd_una_) &&
                        !SeqLt(snd_nxt_, hdr.ack)) {
                        SendSegment(snd_nxt_, rcv_nxt_, AckFlags(), NULLPTR, 0);
                    }
                    break;
                }






                if ((hdr.IsAck() && !SeqLt(snd_nxt_, hdr.ack)) ||
                    (hdr.seq == rcv_nxt_ && (0 < payload_len || hdr.IsFin()))) {
                    last_rx_ = now;
                    keepalive_probes_ = 0;
                }
                const UInt32 seg_end = hdr.seq + payload_len + (hdr.IsFin() ? 1 : 0);
                if (hdr.IsAck()) {












                    if (!SeqLt(snd_nxt_, hdr.ack) &&
                        (SeqLt(snd_wl1_, hdr.ack) ||
                         (snd_wl1_ == hdr.ack && !SeqLt(hdr.seq, snd_wl2_)))) {
                        snd_wnd_ = static_cast<UInt32>(hdr.window) << snd_wscale_;
                        if (snd_wnd_ > max_window_) { max_window_ = snd_wnd_; }
                        snd_wl1_ = hdr.ack;
                        snd_wl2_ = hdr.seq;
                        cc_.snd_wnd = snd_wnd_;









                        if (0 == snd_wnd_ &&
                            (0 < retrans_queue_.size() || 0 < pending_send_.size()) &&
                            (0 == persist_deadline_ || now < persist_deadline_)) {
                            persist_deadline_ = now + persist_interval_;
                            timers_dirty_.store(true, std::memory_order_relaxed);
                        }
                    }









                    ack_not_dup_ = 0 < payload_len || hdr.IsFin() || hdr.IsSyn();
                    OnAckReceived(hdr.ack, hdr.IsEce(), now, &opts);
                    ack_not_dup_ = false;
                }
                if (payload_len > 0 || hdr.IsFin()) {
                    if (hdr.seq == rcv_nxt_) {



                        if (hdr.IsUrg() && urgent_cb_) {
                            urgent_cb_();
                        }









                        const UInt32 prev_rcv = rcv_nxt_;
                        rcv_nxt_ = seg_end;
                        if (0 < payload_len && recv_cb_ && !recv_cb_(payload, payload_len)) {








                            rcv_nxt_ = prev_rcv;
                            rcv_blocked_ = true;
                            ArmWindowUpdateAck(now);
                            break;
                        }
                        if (rcv_blocked_) {
                            ArmWindowUpdateAck(now);
                        }
                        rcv_blocked_ = false;
                        if (TcpState::kEstablished != state_) {



                            break;
                        }
                        while (!ooo_.empty()) {
                            TrimOooToFrontier();



                            auto it = ooo_.find(rcv_nxt_);
                            if (it == ooo_.end()) {
                                break;
                            }
                            const OutSeg& seg = it->second;
                            const UInt32 prev_drain = rcv_nxt_;
                            rcv_nxt_ += static_cast<UInt32>(seg.data.size());

                            if (!seg.data.empty() && recv_cb_ && !recv_cb_(seg.data.data(), static_cast<UInt32>(seg.data.size()))) {




                                rcv_nxt_ = prev_drain;
                                rcv_blocked_ = true;
                                ArmWindowUpdateAck(now);
                                ooo_bytes_ -= static_cast<UInt32>(seg.data.size());
                                ooo_.erase(it);
                                break;
                            }
                            if (TcpState::kEstablished != state_) {




                                return;
                            }
                            ooo_bytes_ -= static_cast<UInt32>(seg.data.size());
                            const bool fin = seg.fin;
                            ooo_.erase(it);
                            if (fin) {


                                ++rcv_nxt_;
                                SendSegment(snd_nxt_, rcv_nxt_, AckFlags(), NULLPTR, 0);
                                Transition(TcpState::kCloseWait);
                                NotifyStateChanged();
                                break;
                            }
                        }
                        if (hdr.IsFin()) {
                            SendSegment(snd_nxt_, rcv_nxt_, AckFlags(), NULLPTR, 0);
                            Transition(TcpState::kCloseWait);
                            NotifyStateChanged();
                        } else if (quickack_) {




                            SendSegment(snd_nxt_, rcv_nxt_, AckFlags(), NULLPTR, 0);
                            quickack_ = false;
                            ack_pending_ = false;
                            ack_count_ = 0;
                            ack_deadline_ = 0;
                        } else {
                            ack_pending_ = true;
                            ++ack_count_;









                            if (2 <= ack_count_ || payload_len > kAdvertisedMss) { SendSegment(snd_nxt_, rcv_nxt_, AckFlags(), NULLPTR, 0);
                                ack_pending_ = false;
                                ack_count_ = 0;
                                ack_deadline_ = 0;
                            } else if (0 == ack_deadline_) {
                                ack_deadline_ = now + kDelayedAckMs * 1000;
                            timers_dirty_.store(true, std::memory_order_relaxed);
                            }
                        }
                    } else if (SeqLt(hdr.seq, rcv_nxt_)) {








                        if (!SeqLt(rcv_nxt_, seg_end)) {




                            dsack_left_ = hdr.seq;
                            dsack_right_ = seg_end;
                            dsack_pending_ = true;
                        }
                        if (SeqLt(rcv_nxt_, seg_end)) {
                            const UInt32 trim_off = rcv_nxt_ - hdr.seq;
                            const UInt32 fresh = payload_len - trim_off;



                            const UInt32 prev_trim = rcv_nxt_;
                            rcv_nxt_ = hdr.seq + payload_len;
                            if (0 == fresh || !recv_cb_ || recv_cb_(payload + trim_off, fresh)) {



                                if (TcpState::kEstablished != state_) {



                                    break;
                                }
                                if (hdr.IsFin()) {


                                    ++rcv_nxt_;
                                    SendSegment(snd_nxt_, rcv_nxt_, AckFlags(), NULLPTR, 0);
                                    Transition(TcpState::kCloseWait);
                                    break;
                                }
                                while (!ooo_.empty()) {
                                    TrimOooToFrontier();



                                    auto it = ooo_.find(rcv_nxt_);
                                    if (it == ooo_.end()) {
                                        break;
                                    }
                                    const OutSeg& os = it->second;
                                    const UInt32 prev_os = rcv_nxt_;
                                    rcv_nxt_ += static_cast<UInt32>(os.data.size());
                                    if (!os.data.empty() && recv_cb_ && !recv_cb_(os.data.data(), static_cast<UInt32>(os.data.size()))) {

                                        rcv_nxt_ = prev_os;
                                        rcv_blocked_ = true;
                                        ArmWindowUpdateAck(now);
                                        ooo_bytes_ -= static_cast<UInt32>(os.data.size());
                                        ooo_.erase(it);
                                        break;
                                    }
                                    if (TcpState::kEstablished != state_) {




                                        return;
                                    }
                                    ooo_bytes_ -= static_cast<UInt32>(os.data.size());
                                    const bool fin = os.fin;
                                    ooo_.erase(it);
                                    if (fin) {
                                        ++rcv_nxt_;
                                        SendSegment(snd_nxt_, rcv_nxt_, AckFlags(), NULLPTR, 0);
                                        Transition(TcpState::kCloseWait);
                                        break;
                                    }
                                }
                            } else {




                                rcv_nxt_ = prev_trim;
                                rcv_blocked_ = true;
                                ArmWindowUpdateAck(now);
                            }
                        }










                        SendDupAck();
                        quickack_ = false;
                    } else {




                        const UInt32 wnd_end = rcv_nxt_ + rcv_wnd_;
                        if (SeqLt(hdr.seq, wnd_end) || hdr.seq == wnd_end) {
                            if ((ooo_bytes_ + payload_len) <= OooCapacity(window_)) {
                                OutSeg entry;
                                entry.data.assign(payload, payload + payload_len);
                                entry.fin = hdr.IsFin();


                                if (timestamps_ok_ && opts_parsed && opts.has_timestamp) {
                                    entry.ts_val = opts.ts_val;
                                }




                                auto existing = ooo_.find(hdr.seq);
                                if (existing != ooo_.end()) {
                                    ooo_bytes_ -= static_cast<UInt32>(existing->second.data.size());
                                }
                                ooo_[hdr.seq] = std::move(entry);
                                ooo_bytes_ += payload_len;
                            }









                        SendDupAck();
                        quickack_ = false;
                        }
                    }
                } else if (0 == payload_len) {

                    if (hdr.seq == (rcv_nxt_ - 1)) {
                        SendSegment(snd_nxt_, rcv_nxt_, AckFlags(), NULLPTR, 0);
                    }
                }
                break;
            }
            case TcpState::kFinWait1: {


                const bool fin_consumed =
                    ProcessClosingData(payload, payload_len, hdr.seq, hdr.IsFin(), now,
                                       (timestamps_ok_ && opts_parsed && opts.has_timestamp) ? opts.ts_val : 0);
                if (TcpState::kClosed == state_) {





                    break;
                }
                if (hdr.IsAck()) {





                    if (!SeqLt(snd_nxt_, hdr.ack) &&
                        (SeqLt(snd_wl1_, hdr.ack) ||
                         (snd_wl1_ == hdr.ack && !SeqLt(hdr.seq, snd_wl2_)))) {
                        snd_wnd_ = static_cast<UInt32>(hdr.window) << snd_wscale_;
                        if (snd_wnd_ > max_window_) { max_window_ = snd_wnd_; }
                        snd_wl1_ = hdr.ack;
                        snd_wl2_ = hdr.seq;
                        cc_.snd_wnd = snd_wnd_;
                    }
                    OnAckReceived(hdr.ack, hdr.IsEce(), now, NULLPTR);
                }
                if (fin_consumed) {




                    if (hdr.IsAck() && hdr.ack == snd_nxt_) {
                        Transition(TcpState::kTimeWait);
                        EnterTimeWait(now);
                    } else {
                        Transition(TcpState::kClosing);
                    }
                    break;
                }
                if (hdr.IsFin()) {





                    if (hdr.seq + payload_len == rcv_nxt_) {
                        ++rcv_nxt_;
                        SendSegment(snd_nxt_, rcv_nxt_, AckFlags(), NULLPTR, 0);
                        if (hdr.IsAck() && hdr.ack == snd_nxt_) {
                            Transition(TcpState::kTimeWait);
                            EnterTimeWait(now);
                        } else {
                            Transition(TcpState::kClosing);
                        }
                        break;
                    }
                    if (hdr.seq == rcv_nxt_ - 1) {

                        SendSegment(snd_nxt_, rcv_nxt_, AckFlags(), NULLPTR, 0);
                        if (hdr.IsAck() && hdr.ack == snd_nxt_) {
                            Transition(TcpState::kTimeWait);
                            EnterTimeWait(now);
                        } else {
                            Transition(TcpState::kClosing);
                        }
                        break;
                    }







                }
                if (hdr.IsAck() && hdr.ack == snd_nxt_) {
                    Transition(TcpState::kFinWait2);
                    finwait2_deadline_ = now + finwait2_timeout_;
                    timers_dirty_.store(true, std::memory_order_relaxed);
                }
                break;
            }
            case TcpState::kFinWait2: {
                const bool fin_consumed =
                    ProcessClosingData(payload, payload_len, hdr.seq, hdr.IsFin(), now,
                                       (timestamps_ok_ && opts_parsed && opts.has_timestamp) ? opts.ts_val : 0);
                if (TcpState::kClosed == state_) {





                    break;
                }
                if (hdr.IsAck()) {





                    if (!SeqLt(snd_nxt_, hdr.ack) &&
                        (SeqLt(snd_wl1_, hdr.ack) ||
                         (snd_wl1_ == hdr.ack && !SeqLt(hdr.seq, snd_wl2_)))) {
                        snd_wnd_ = static_cast<UInt32>(hdr.window) << snd_wscale_;
                        if (snd_wnd_ > max_window_) { max_window_ = snd_wnd_; }
                        snd_wl1_ = hdr.ack;
                        snd_wl2_ = hdr.seq;
                        cc_.snd_wnd = snd_wnd_;
                    }
                    OnAckReceived(hdr.ack, hdr.IsEce(), now, NULLPTR);
                }
                if (fin_consumed) {



                    Transition(TcpState::kTimeWait);
                    EnterTimeWait(now);
                    break;
                }
                if (hdr.IsFin()) {



                    if (hdr.seq + payload_len == rcv_nxt_) {
                        ++rcv_nxt_;
                        SendSegment(snd_nxt_, rcv_nxt_, AckFlags(), NULLPTR, 0);
                        Transition(TcpState::kTimeWait);
                        EnterTimeWait(now);
                    } else if (hdr.seq == rcv_nxt_ - 1) {

                        SendSegment(snd_nxt_, rcv_nxt_, AckFlags(), NULLPTR, 0);
                        Transition(TcpState::kTimeWait);
                        EnterTimeWait(now);
                    }



                }
                break;
            }
            case TcpState::kCloseWait:










                ProcessClosingData(payload, payload_len, hdr.seq, hdr.IsFin(), now);
                if (TcpState::kClosed == state_) {





                    break;
                }





                if ((hdr.IsAck() && !SeqLt(snd_nxt_, hdr.ack)) ||
                    (hdr.IsFin() && SeqLt(hdr.seq, rcv_nxt_)) ||
                    0 < payload_len) {
                    last_rx_ = now;
                    keepalive_probes_ = 0;
                }
                if (hdr.IsAck()) {





                    if (!SeqLt(snd_nxt_, hdr.ack) &&
                        (SeqLt(snd_wl1_, hdr.ack) ||
                         (snd_wl1_ == hdr.ack && !SeqLt(hdr.seq, snd_wl2_)))) {
                        snd_wnd_ = static_cast<UInt32>(hdr.window) << snd_wscale_;
                        if (snd_wnd_ > max_window_) { max_window_ = snd_wnd_; }
                        snd_wl1_ = hdr.ack;
                        snd_wl2_ = hdr.seq;
                        cc_.snd_wnd = snd_wnd_;
                    }
                    OnAckReceived(hdr.ack, hdr.IsEce(), now, NULLPTR);
                    if (0 < pending_send_.size()) {
                        FlushPendingSend(now);
                    }
                }




                if (hdr.IsFin() && (hdr.seq == (rcv_nxt_ - 1) || SeqLt(hdr.seq, rcv_nxt_))) {
                    SendSegment(snd_nxt_, rcv_nxt_, AckFlags(), NULLPTR, 0);
                }
                break;
            case TcpState::kLastAck: {
                if (hdr.IsAck() && hdr.ack == snd_nxt_) {
                    Transition(TcpState::kClosed);
                } else if (hdr.IsFin() && hdr.seq == (rcv_nxt_ - 1)) {


                    SendSegment(snd_nxt_, rcv_nxt_, AckFlags(), NULLPTR, 0);
                } else if (0 < payload_len || hdr.IsFin()) {



                    SendSegment(snd_nxt_, rcv_nxt_, AckFlags(), NULLPTR, 0);
                }
                break;
            }
            case TcpState::kClosing: {
                if (hdr.IsAck() && hdr.ack == snd_nxt_) {
                    Transition(TcpState::kTimeWait);
                    EnterTimeWait(now);
                } else if (hdr.IsFin() && hdr.seq == (rcv_nxt_ - 1)) {

                    SendSegment(snd_nxt_, rcv_nxt_, AckFlags(), NULLPTR, 0);
                } else if (0 < payload_len || hdr.IsFin()) {

                    SendSegment(snd_nxt_, rcv_nxt_, AckFlags(), NULLPTR, 0);
                }
                break;
            }
            case TcpState::kTimeWait: {


                if (!hdr.IsRst() &&
                    (hdr.seq == (rcv_nxt_ - 1) || SeqLt(hdr.seq, rcv_nxt_))) {
                    SendSegment(snd_nxt_, rcv_nxt_, AckFlags(), NULLPTR, 0);
                }
                break;
            }
            case TcpState::kListen:
            case TcpState::kClosed:
            default:
                break;
            }
        }

        TcpListener::TcpListener(const Endpoint& local, UInt32 backlog, TxSink sink) noexcept
            : local_(local), backlog_(backlog), sink_(std::move(sink)) {
            next_iss_ = static_cast<UInt32>(0x10000000 | (local.port << 16));
            if (0 < backlog_) {
                syn_queue_ = new (std::nothrow) SynEntry[backlog_]();
            }
        }

        TcpListener::~TcpListener() noexcept {
            delete[] syn_queue_;
            syn_queue_ = NULLPTR;
        }

        bool TcpListener::OnSyn(const Byte* data, UInt32 len, const Endpoint& remote) noexcept {
            TcpHdr hdr;
            if (!ParseTcp(data, len, hdr) || !hdr.IsSyn() || hdr.IsAck()) {
                return false;
            }
            const UInt64 now_us = static_cast<UInt64>(
                std::chrono::duration_cast<std::chrono::microseconds>(
                    std::chrono::steady_clock::now().time_since_epoch()).count());
            if (NULLPTR == syn_queue_) {
                return false;
            }





            for (UInt32 i = 0; i < pending_; ++i) {
                SynEntry& entry = syn_queue_[i];
                if (entry.remote.family == remote.family && entry.remote.port == remote.port &&
                    entry.remote.addr[0] == remote.addr[0] && entry.remote.addr[1] == remote.addr[1] &&
                    entry.remote.addr[2] == remote.addr[2] && entry.remote.addr[3] == remote.addr[3]) {
                    const Byte* payload = data + hdr.payload_off;
                    const UInt32 payload_len = len - hdr.payload_off;
                    const UInt16 synack_win =
                        static_cast<UInt16>(((0 < rcv_buf_) ? rcv_buf_ : kDefaultWindow) >> 7);
                    SendSegmentPacket(local_, remote, entry.iss, hdr.seq + 1,
                                      kFlagSyn | kFlagAck, payload, payload_len, synack_win, sink_, 7);
                    entry.created_us = now_us;
                    return true;
                }
            }




            constexpr UInt64 kSynEntryTimeoutUs = 30ull * 1000000ull;
            for (UInt32 i = 0; i < pending_; ++i) {
                if (now_us - syn_queue_[i].created_us > kSynEntryTimeoutUs) {
                    for (UInt32 j = i; j + 1 < pending_; ++j) {
                        syn_queue_[j] = syn_queue_[j + 1];
                    }
                    --pending_;
                    break;
                }
            }
            if (pending_ >= backlog_) {
                return false;
            }
            const UInt32 iss = next_iss_++;
            SynEntry& entry = syn_queue_[pending_];
            entry.remote = remote;
            entry.iss = iss;
            entry.created_us = now_us;








            const Byte* payload = data + hdr.payload_off;
            const UInt32 payload_len = len - hdr.payload_off;
            const UInt16 synack_win = static_cast<UInt16>(((0 < rcv_buf_) ? rcv_buf_ : kDefaultWindow) >> 7);
            SendSegmentPacket(local_, remote, iss, hdr.seq + 1, kFlagSyn | kFlagAck, payload, payload_len,
                              synack_win, sink_, 7);
            ++pending_;
            return true;
        }

        void TcpListener::OnSynAck(const Byte* data, UInt32 len, const Endpoint& remote) noexcept {
            TcpHdr hdr;
            if (!ParseTcp(data, len, hdr) || !hdr.IsAck()) {
                return;
            }
            for (UInt32 i = 0; i < pending_; ++i) {
                SynEntry& entry = syn_queue_[i];
                if (entry.remote.addr[0] == remote.addr[0] &&
                    entry.remote.port == remote.port &&
                    hdr.ack == (entry.iss + 1)) {

                    for (UInt32 j = i; j + 1 < pending_; ++j) {
                        syn_queue_[j] = syn_queue_[j + 1];
                    }
                    --pending_;
                    break;
                }
            }
        }
    }
}

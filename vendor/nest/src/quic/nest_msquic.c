#include "../nest.h"

#include "nest_quic_shim.h"

const char* nest_msquic_impl_version(void)
{
    return "msquic 2.7.0 (toeplitz, sliding_window_extremum, range)";
}

uint32_t nest_msquic_toeplitz_hash(const uint8_t* key, size_t key_len,
                                   const uint8_t* data, size_t len)
{
    CXPLAT_TOEPLITZ_HASH toeplitz;
    size_t copy_len;

    if (key == NULL || data == NULL || key_len < 4u ||
        len > CXPLAT_TOEPLITZ_INPUT_SIZE_MAX ||
        key_len < len + CXPLAT_TOEPLITZ_OUPUT_SIZE) {
        return 0;
    }

    memset(&toeplitz, 0, sizeof(toeplitz));
    copy_len = key_len < sizeof(toeplitz.HashKey)
                   ? key_len
                   : sizeof(toeplitz.HashKey);
    memcpy(toeplitz.HashKey, key, copy_len);
    toeplitz.InputSize = (CXPLAT_TOEPLITZ_INPUT_SIZE)len;

    CxPlatToeplitzHashInitialize(&toeplitz);
    return CxPlatToeplitzHashCompute(
        &toeplitz, data, (uint32_t)len, 0);
}

static int msquic_test_toeplitz(void)
{
    static const uint8_t tuple[12] = {
        10, 0, 0, 1, 10, 0, 0, 2, 0x12, 0x34, 0x56, 0x78
    };
    uint8_t key_a[40];
    uint8_t key_b[40];

    for (size_t i = 0; i < sizeof(key_a); ++i) {
        key_a[i] = (i & 1u) ? 0x5au : 0x6du;
        key_b[i] = (uint8_t)i;
    }

    if (nest_msquic_toeplitz_hash(key_a, sizeof(key_a),
                                  tuple, sizeof(tuple)) != 0x83a683a6u) {
        return -1;
    }
    if (nest_msquic_toeplitz_hash(key_a, sizeof(key_a),
                                  (const uint8_t*)"hello", 5) != 0xd1aed1aeu) {
        return -2;
    }
    if (nest_msquic_toeplitz_hash(key_b, sizeof(key_b),
                                  tuple, sizeof(tuple)) != 0x5b162bacu) {
        return -3;
    }
    return 0;
}

static int msquic_test_sliding_window(void)
{
    QUIC_SLIDING_WINDOW_EXTREMUM_ENTRY entries[4];
    QUIC_SLIDING_WINDOW_EXTREMUM_ENTRY entry;
    QUIC_SLIDING_WINDOW_EXTREMUM window;

    window = QuicSlidingWindowExtremumInitialize(100, 4, entries);
    QuicSlidingWindowExtremumUpdateMax(&window, 10, 0);
    QuicSlidingWindowExtremumUpdateMax(&window, 20, 10);
    QuicSlidingWindowExtremumUpdateMax(&window, 15, 20);
    if (QuicSlidingWindowExtremumGet(&window, &entry) != QUIC_STATUS_SUCCESS ||
        entry.Value != 20 || entry.Time != 10) {
        return -1;
    }
    QuicSlidingWindowExtremumUpdateMax(&window, 5, 111);
    if (QuicSlidingWindowExtremumGet(&window, &entry) != QUIC_STATUS_SUCCESS ||
        entry.Value != 15 || entry.Time != 20) {
        return -2;
    }
    QuicSlidingWindowExtremumUpdateMax(&window, 30, 200);
    if (QuicSlidingWindowExtremumGet(&window, &entry) != QUIC_STATUS_SUCCESS ||
        entry.Value != 30 || entry.Time != 200) {
        return -3;
    }
    QuicSlidingWindowExtremumReset(&window);
    if (QuicSlidingWindowExtremumGet(&window, &entry) != QUIC_STATUS_NOT_FOUND) {
        return -4;
    }

    window = QuicSlidingWindowExtremumInitialize(50, 4, entries);
    QuicSlidingWindowExtremumUpdateMin(&window, 100, 0);
    QuicSlidingWindowExtremumUpdateMin(&window, 50, 5);
    QuicSlidingWindowExtremumUpdateMin(&window, 75, 10);
    if (QuicSlidingWindowExtremumGet(&window, &entry) != QUIC_STATUS_SUCCESS ||
        entry.Value != 50 || entry.Time != 5) {
        return -5;
    }
    QuicSlidingWindowExtremumUpdateMin(&window, 40, 100);
    if (QuicSlidingWindowExtremumGet(&window, &entry) != QUIC_STATUS_SUCCESS ||
        entry.Value != 40 || entry.Time != 100) {
        return -6;
    }
    return 0;
}

static int msquic_test_range(void)
{
    QUIC_RANGE range;
    QUIC_SUBRANGE* sub;
    BOOLEAN updated = FALSE;
    BOOLEAN is_last = FALSE;
    uint64_t count = 0;

    QuicRangeInitialize(
        QUIC_RANGE_NO_MAX_ALLOC_SIZE,
        QUIC_RANGE_MODE_ARRAY | QUIC_RANGE_MODE_TIERED,
        &range);

    if (QuicRangeAddRange(&range, 10, 5, &updated) == NULL || !updated ||
        QuicRangeSize(&range) != 1) {
        QuicRangeUninitialize(&range);
        return -1;
    }
    if (QuicRangeAddRange(&range, 20, 5, &updated) == NULL || !updated ||
        QuicRangeSize(&range) != 2) {
        QuicRangeUninitialize(&range);
        return -2;
    }
    sub = QuicRangeAddRange(&range, 14, 7, &updated);
    if (sub == NULL || !updated || QuicRangeSize(&range) != 1 ||
        sub->Low != 10 || sub->Count != 15) {
        QuicRangeUninitialize(&range);
        return -3;
    }
    if (!QuicRangeGetRange(&range, 14, &count, &is_last) ||
        count != 11 || !is_last) {
        QuicRangeUninitialize(&range);
        return -4;
    }
    QuicRangeSetMin(&range, 12);
    if (QuicRangeGetMin(&range) != 12 || QuicRangeGetMax(&range) != 24) {
        QuicRangeUninitialize(&range);
        return -5;
    }
    if (!QuicRangeAddValue(&range, 30) || QuicRangeSize(&range) != 2) {
        QuicRangeUninitialize(&range);
        return -6;
    }
    for (uint64_t i = 0; i < 600; ++i) {
        if (!QuicRangeAddValue(&range, 1000 + i * 2)) {
            QuicRangeUninitialize(&range);
            return -7;
        }
    }
    if (QuicRangeSize(&range) != 602 ||
        range.Mode != QUIC_RANGE_MODE_TIERED ||
        QuicRangeGetMin(&range) != 12 ||
        QuicRangeGetMax(&range) != 2198) {
        QuicRangeUninitialize(&range);
        return -8;
    }
    if (!QuicRangeRemoveSubranges(&range, 0, 595) ||
        QuicRangeSize(&range) != 7 ||
        range.Mode != QUIC_RANGE_MODE_ARRAY) {
        QuicRangeUninitialize(&range);
        return -9;
    }

    QuicRangeUninitialize(&range);
    return 0;
}

int nest_msquic_self_test(void)
{
    int ret;

    if ((ret = msquic_test_toeplitz()) != 0)
        return ret;
    if ((ret = msquic_test_sliding_window()) != 0)
        return -16 + ret;
    if ((ret = msquic_test_range()) != 0)
        return -32 + ret;
    return 0;
}

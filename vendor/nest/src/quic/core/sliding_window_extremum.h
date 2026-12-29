#pragma once

#if defined(__cplusplus)
extern "C" {
#endif

typedef struct QUIC_SLIDING_WINDOW_EXTREMUM_ENTRY {

    uint64_t Value;

    uint64_t Time;

} QUIC_SLIDING_WINDOW_EXTREMUM_ENTRY;


typedef struct QUIC_SLIDING_WINDOW_EXTREMUM {




    uint64_t EntryLifetime;




    uint32_t WindowCapacity;




    uint32_t WindowSize;




    uint32_t WindowHead;




    QUIC_SLIDING_WINDOW_EXTREMUM_ENTRY* Extremums;

} QUIC_SLIDING_WINDOW_EXTREMUM;




_IRQL_requires_max_(DISPATCH_LEVEL)
QUIC_SLIDING_WINDOW_EXTREMUM
QuicSlidingWindowExtremumInitialize(
    _In_ uint64_t EntryLifetime,
    _In_ uint32_t WindowCapacity,
    _In_ QUIC_SLIDING_WINDOW_EXTREMUM_ENTRY* Entries
    );




_IRQL_requires_max_(DISPATCH_LEVEL)
void
QuicSlidingWindowExtremumReset(
    _In_ QUIC_SLIDING_WINDOW_EXTREMUM* Window
    );




_IRQL_requires_max_(DISPATCH_LEVEL)
QUIC_STATUS
QuicSlidingWindowExtremumGet(
    _In_ const QUIC_SLIDING_WINDOW_EXTREMUM* Window,
    _Inout_ QUIC_SLIDING_WINDOW_EXTREMUM_ENTRY* Entry
    );







_IRQL_requires_max_(DISPATCH_LEVEL)
void
QuicSlidingWindowExtremumUpdateMin(
    _In_ QUIC_SLIDING_WINDOW_EXTREMUM* Window,
    _In_ uint64_t NewValue,
    _In_ uint64_t NewTime
    );







_IRQL_requires_max_(DISPATCH_LEVEL)
void
QuicSlidingWindowExtremumUpdateMax(
    _In_ QUIC_SLIDING_WINDOW_EXTREMUM* Window,
    _In_ uint64_t NewValue,
    _In_ uint64_t NewTime
    );

#if defined(__cplusplus)
}
#endif

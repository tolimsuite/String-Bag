#pragma once

#include "range_subrange.h"

#if defined(__cplusplus)
extern "C" {
#endif

typedef struct QUIC_RANGE_TIERED QUIC_RANGE_TIERED;


#define QUIC_RANGE_TIERED_BLOCK_CAPACITY 256u

#define QUIC_RANGE_TIERED_BLOCK_BYTES \
    (QUIC_RANGE_TIERED_BLOCK_CAPACITY * sizeof(QUIC_SUBRANGE))

#define QUIC_RANGE_TIERED_DIRECTORY_CAPACITY 256u

#define QUIC_RANGE_TIERED_PROMOTE_LENGTH \
    QUIC_RANGE_TIERED_BLOCK_CAPACITY





BOOLEAN
QuicRangeTieredCanPromote(
    _In_ uint32_t MaxAllocSize
    );






_IRQL_requires_max_(DISPATCH_LEVEL)
_Success_(return != NULL)
QUIC_SUBRANGE*
QuicRangeTieredConvertAndInsert(
    _Inout_updates_(InitialLength) QUIC_SUBRANGE* InitialBlock,
    _In_ uint32_t InitialLength,
    _In_ uint32_t MaxAllocSize,
    _In_ uint32_t Index,
    _In_ uint64_t Low,
    _In_ uint64_t Count,
    _Out_ QUIC_RANGE_TIERED** NewTiered
    );







_IRQL_requires_max_(DISPATCH_LEVEL)
_Success_(return != NULL)
QUIC_SUBRANGE*
QuicRangeTieredInsert(
    _Inout_ QUIC_RANGE_TIERED* Tiered,
    _In_ uint32_t MaxAllocSize,
    _In_ uint32_t Index,
    _In_ uint64_t Low,
    _In_ uint64_t Count
    );





_IRQL_requires_max_(DISPATCH_LEVEL)
void
QuicRangeTieredRemove(
    _Inout_ QUIC_RANGE_TIERED* Tiered,
    _In_ uint32_t Index,
    _In_ uint32_t Count
    );




uint32_t
QuicRangeTieredSize(
    _In_ const QUIC_RANGE_TIERED* Tiered
    );




_IRQL_requires_max_(DISPATCH_LEVEL)
void
QuicRangeTieredUninitialize(
    _In_ QUIC_RANGE_TIERED* Tiered
    );




QUIC_SUBRANGE*
QuicRangeTieredGet(
    _In_ const QUIC_RANGE_TIERED* Tiered,
    _In_ uint32_t Index
    );




uint32_t
QuicRangeTieredGetAllocatedBytes(
    _In_ const QUIC_RANGE_TIERED* Tiered
    );




uint32_t
QuicRangeTieredGetCapacity(
    _In_ const QUIC_RANGE_TIERED* Tiered
    );

#if defined(__cplusplus)
}
#endif

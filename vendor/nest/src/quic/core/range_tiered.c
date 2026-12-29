#include "../nest_quic_shim.h"
#include "range_tiered.h"
#ifdef QUIC_CLOG
#include "range_tiered.c.clog.h"
#endif

struct QUIC_RANGE_TIERED {


    QUIC_SUBRANGE* Blocks[QUIC_RANGE_TIERED_DIRECTORY_CAPACITY];

    uint16_t Starts[QUIC_RANGE_TIERED_DIRECTORY_CAPACITY];

    uint32_t UsedLength;

    uint16_t ActiveBlockCount;
    uint16_t AllocatedBlockCount;

    uint16_t MaxBlockCount;

};

CXPLAT_STATIC_ASSERT(
    sizeof(QUIC_RANGE_TIERED) < QUIC_RANGE_TIERED_BLOCK_BYTES,
    "Tiered range directory must fit in less than one range block");

BOOLEAN
QuicRangeTieredCanPromote(
    _In_ uint32_t MaxAllocSize
    )
{

    return MaxAllocSize >= (uint32_t)sizeof(QUIC_RANGE_TIERED) + 2U * QUIC_RANGE_TIERED_BLOCK_BYTES;
}





static uint16_t
QuicRangeTieredGetRequiredBlockCount(
    _In_ uint32_t SubRangeCount
    )
{
    CXPLAT_DBG_ASSERT(
        SubRangeCount <= QUIC_RANGE_TIERED_DIRECTORY_CAPACITY * QUIC_RANGE_TIERED_BLOCK_CAPACITY);


    if (SubRangeCount == 0) {
        return 0;
    }


    const uint32_t BlockCount =
        (SubRangeCount + QUIC_RANGE_TIERED_BLOCK_CAPACITY - 1) / QUIC_RANGE_TIERED_BLOCK_CAPACITY;
    CXPLAT_DBG_ASSERT(BlockCount <= UINT16_MAX);
    return (uint16_t)BlockCount;
}






static uint32_t
QuicRangeTieredGetBlockSubRangeCount(
    _In_ const QUIC_RANGE_TIERED* Tiered,
    _In_ uint32_t BlockIndex
    )
{
    CXPLAT_DBG_ASSERT(BlockIndex < Tiered->ActiveBlockCount);

    if (BlockIndex + 1 < Tiered->ActiveBlockCount) {
        return QUIC_RANGE_TIERED_BLOCK_CAPACITY;
    }

    const uint32_t BlockStart = (uint32_t)BlockIndex * QUIC_RANGE_TIERED_BLOCK_CAPACITY;
    CXPLAT_DBG_ASSERT(Tiered->UsedLength >= BlockStart);
    const uint32_t BlockSubRangeCount = Tiered->UsedLength - BlockStart;
    CXPLAT_DBG_ASSERT(BlockSubRangeCount <= QUIC_RANGE_TIERED_BLOCK_CAPACITY);
    return BlockSubRangeCount;
}




static uint32_t
QuicRangeTieredGetPhysicalSlotIndex(
    _In_ const QUIC_RANGE_TIERED* Tiered,
    _In_ uint32_t BlockIndex,
    _In_ uint32_t LogicalIndex
    )
{
    return (Tiered->Starts[BlockIndex] + LogicalIndex) % QUIC_RANGE_TIERED_BLOCK_CAPACITY;
}





static QUIC_SUBRANGE*
QuicRangeTieredGetBlockSlot(
    _In_ const QUIC_RANGE_TIERED* Tiered,
    _In_ uint32_t BlockIndex,
    _In_ uint32_t Slot
    )
{
    const uint32_t PhysicalSlot = QuicRangeTieredGetPhysicalSlotIndex(Tiered, BlockIndex, Slot);
    return &Tiered->Blocks[BlockIndex][PhysicalSlot];
}





static void
QuicRangeTieredFreeLastBlock(
    _Inout_ QUIC_RANGE_TIERED* Tiered
    )
{
    CXPLAT_DBG_ASSERT(Tiered->AllocatedBlockCount != 0);

    const uint32_t BlockIndex = --Tiered->AllocatedBlockCount;
    QUIC_SUBRANGE* Block = Tiered->Blocks[BlockIndex];
    Tiered->Blocks[BlockIndex] = NULL;
    Tiered->Starts[BlockIndex] = 0;
    CXPLAT_FREE(Block, QUIC_POOL_RANGE);
}





static void
QuicRangeTieredReleaseExcessBlocks(
    _Inout_ QUIC_RANGE_TIERED* Tiered
    )
{

    if (Tiered->AllocatedBlockCount <= 1 ||
        (uint32_t)Tiered->ActiveBlockCount * 4 >= Tiered->AllocatedBlockCount) {
        return;
    }


    const uint32_t RetainedBlockCount = (uint32_t)Tiered->ActiveBlockCount + 1;

    while (Tiered->AllocatedBlockCount > RetainedBlockCount) {
        QuicRangeTieredFreeLastBlock(Tiered);
    }
}





static void
QuicRangeTieredFreeStorage(
    QUIC_RANGE_TIERED* Tiered
    )
{
    while (Tiered->AllocatedBlockCount != 0) {
        QuicRangeTieredFreeLastBlock(Tiered);
    }
    CXPLAT_FREE(Tiered, QUIC_POOL_RANGE);
}

QUIC_SUBRANGE*
QuicRangeTieredGet(
    _In_ const QUIC_RANGE_TIERED* Tiered,
    _In_ uint32_t Index
    )
{
    CXPLAT_DBG_ASSERT(Index < Tiered->UsedLength);
    return QuicRangeTieredGetBlockSlot(
        Tiered,
        Index / QUIC_RANGE_TIERED_BLOCK_CAPACITY,
        Index % QUIC_RANGE_TIERED_BLOCK_CAPACITY);
}

uint32_t
QuicRangeTieredSize(
    _In_ const QUIC_RANGE_TIERED* Tiered
    )
{
    return Tiered->UsedLength;
}






static BOOLEAN
QuicRangeTieredEnsureActiveBlocks(
    _Inout_ QUIC_RANGE_TIERED* Tiered,
    _In_ uint32_t RequiredBlockCount
    )
{

    if (RequiredBlockCount > Tiered->MaxBlockCount) {
        return FALSE;
    }


    const uint32_t OriginalAllocated = Tiered->AllocatedBlockCount;
    while (Tiered->AllocatedBlockCount < RequiredBlockCount) {

        QUIC_SUBRANGE* Block =
            CXPLAT_ALLOC_NONPAGED(QUIC_RANGE_TIERED_BLOCK_BYTES, QUIC_POOL_RANGE);
        if (Block == NULL) {
            QuicTraceEvent(
                AllocFailure,
                "Allocation of '%s' failed. (%llu bytes)",
                "tiered range block",
                (unsigned long long)QUIC_RANGE_TIERED_BLOCK_BYTES);
            goto Error;
        }

        const uint32_t BlockIndex = Tiered->AllocatedBlockCount++;
        Tiered->Blocks[BlockIndex] = Block;
        Tiered->Starts[BlockIndex] = 0;
    }


    while (Tiered->ActiveBlockCount < RequiredBlockCount) {
        Tiered->Starts[Tiered->ActiveBlockCount] = 0;
        Tiered->ActiveBlockCount++;
    }
    return TRUE;

Error:


    while (Tiered->AllocatedBlockCount > OriginalAllocated) {
        QuicRangeTieredFreeLastBlock(Tiered);
    }
    return FALSE;
}










static void
QuicRangeTieredInsertLocal(
    _Inout_ QUIC_RANGE_TIERED* Tiered,
    _In_ uint32_t BlockIndex,
    _In_ uint32_t Count,
    _In_ uint32_t Index,
    _In_ const QUIC_SUBRANGE* Value
    )
{
    CXPLAT_DBG_ASSERT(Count < QUIC_RANGE_TIERED_BLOCK_CAPACITY);
    CXPLAT_DBG_ASSERT(Index <= Count);

    const uint32_t PrefixCount = Index;
    const uint32_t SuffixCount = Count - Index;
    const uint32_t OriginalStart = Tiered->Starts[BlockIndex];
    const uint32_t PhysicalIndex = QuicRangeTieredGetPhysicalSlotIndex(Tiered, BlockIndex, Index);
    const BOOLEAN PrefixIsContiguous =
        PrefixCount == 0 ||
        (OriginalStart != 0 &&
         (uint32_t)OriginalStart + PrefixCount <= QUIC_RANGE_TIERED_BLOCK_CAPACITY);
    const BOOLEAN SuffixIsContiguous =
        (uint32_t)PhysicalIndex + SuffixCount < QUIC_RANGE_TIERED_BLOCK_CAPACITY;

    CXPLAT_DBG_ASSERT(PrefixIsContiguous || SuffixIsContiguous);

    if (PrefixIsContiguous &&
        (!SuffixIsContiguous || PrefixCount < SuffixCount)) {

        if (PrefixCount != 0) {
            memmove(
                Tiered->Blocks[BlockIndex] + OriginalStart - 1,
                Tiered->Blocks[BlockIndex] + OriginalStart,
                PrefixCount * sizeof(QUIC_SUBRANGE));
        }
        Tiered->Starts[BlockIndex] =
            (uint16_t)((OriginalStart + QUIC_RANGE_TIERED_BLOCK_CAPACITY - 1) %
                QUIC_RANGE_TIERED_BLOCK_CAPACITY);
    } else {
        if (SuffixCount != 0) {
            memmove(
                Tiered->Blocks[BlockIndex] + PhysicalIndex + 1,
                Tiered->Blocks[BlockIndex] + PhysicalIndex,
                SuffixCount * sizeof(QUIC_SUBRANGE));
        }
    }


    *QuicRangeTieredGetBlockSlot(Tiered, BlockIndex, Index) = *Value;
}





static void
QuicRangeTieredRemoveLocal(
    _Inout_ QUIC_RANGE_TIERED* Tiered,
    _In_ uint32_t BlockIndex,
    _In_ uint32_t Count,
    _In_ uint32_t Index
    )
{
    CXPLAT_DBG_ASSERT(Count > 0);
    CXPLAT_DBG_ASSERT(Index < Count);

    const uint32_t PrefixCount = Index;
    const uint32_t SuffixCount = Count - Index - 1;
    const uint32_t OriginalStart = Tiered->Starts[BlockIndex];
    const uint32_t PhysicalIndex = QuicRangeTieredGetPhysicalSlotIndex(Tiered, BlockIndex, Index);
    const BOOLEAN PrefixIsContiguous =
        (uint32_t)OriginalStart + PrefixCount < QUIC_RANGE_TIERED_BLOCK_CAPACITY;
    const BOOLEAN SuffixIsContiguous =
        (uint32_t)PhysicalIndex + SuffixCount < QUIC_RANGE_TIERED_BLOCK_CAPACITY;

    CXPLAT_DBG_ASSERT(PrefixIsContiguous || SuffixIsContiguous);

    if (PrefixIsContiguous &&
        (!SuffixIsContiguous || PrefixCount < SuffixCount)) {
        if (PrefixCount != 0) {
            memmove(
                Tiered->Blocks[BlockIndex] + OriginalStart + 1,
                Tiered->Blocks[BlockIndex] + OriginalStart,
                PrefixCount * sizeof(QUIC_SUBRANGE));
        }
        Tiered->Starts[BlockIndex] =
            (uint16_t)((OriginalStart + 1) % QUIC_RANGE_TIERED_BLOCK_CAPACITY);
        return;
    }

    if (SuffixCount != 0) {
        memmove(
            Tiered->Blocks[BlockIndex] + PhysicalIndex,
            Tiered->Blocks[BlockIndex] + PhysicalIndex + 1,
            SuffixCount * sizeof(QUIC_SUBRANGE));
    }
}





static void
QuicRangeTieredRemoveOne(
    _Inout_ QUIC_RANGE_TIERED* Tiered,
    _In_ uint32_t Index
    )
{
    CXPLAT_DBG_ASSERT(Index < Tiered->UsedLength);


    const uint32_t OldBlockCount = Tiered->ActiveBlockCount;
    const uint32_t BlockIndex = Index / QUIC_RANGE_TIERED_BLOCK_CAPACITY;
    const uint32_t LocalIndex = Index % QUIC_RANGE_TIERED_BLOCK_CAPACITY;
    QuicRangeTieredRemoveLocal(
        Tiered,
        BlockIndex,
        QuicRangeTieredGetBlockSubRangeCount(Tiered, BlockIndex),
        LocalIndex);


    for (uint32_t i = BlockIndex + 1; i < OldBlockCount; ++i) {
        const QUIC_SUBRANGE Carry = *QuicRangeTieredGetBlockSlot(Tiered, i, 0);
        Tiered->Starts[i] = (uint16_t)((Tiered->Starts[i] + 1) % QUIC_RANGE_TIERED_BLOCK_CAPACITY);
        *QuicRangeTieredGetBlockSlot(Tiered, i - 1, QUIC_RANGE_TIERED_BLOCK_CAPACITY - 1) = Carry;
    }


    Tiered->UsedLength--;
    Tiered->ActiveBlockCount = QuicRangeTieredGetRequiredBlockCount(Tiered->UsedLength);
}

_IRQL_requires_max_(DISPATCH_LEVEL)
_Success_(return != NULL)
QUIC_SUBRANGE*
QuicRangeTieredInsert(
    _Inout_ QUIC_RANGE_TIERED* Tiered,
    _In_ uint32_t MaxAllocSize,
    _In_ uint32_t Index,
    _In_ uint64_t Low,
    _In_ uint64_t Count
    )
{
    CXPLAT_DBG_ASSERT(Index <= Tiered->UsedLength);

    if (Tiered->UsedLength == QuicRangeTieredGetCapacity(Tiered)) {

        if (MaxAllocSize == QUIC_MAX_RANGE_ALLOC_SIZE || Index == 0) {
            return NULL;
        }

        QuicRangeTieredRemoveOne(Tiered, 0);
        Index--;
    }

    const uint32_t RequiredBlockCount =
        QuicRangeTieredGetRequiredBlockCount(Tiered->UsedLength + 1);

    if (!QuicRangeTieredEnsureActiveBlocks(Tiered, RequiredBlockCount)) {
        return NULL;
    }

    uint32_t BlockIndex = Index / QUIC_RANGE_TIERED_BLOCK_CAPACITY;
    uint32_t LocalIndex = Index % QUIC_RANGE_TIERED_BLOCK_CAPACITY;
    QUIC_SUBRANGE Carry = {Low, Count};


    for (;;) {
        const uint32_t BlockSubRangeCount =
            QuicRangeTieredGetBlockSubRangeCount(Tiered, BlockIndex);

        if (BlockSubRangeCount < QUIC_RANGE_TIERED_BLOCK_CAPACITY) {
            QuicRangeTieredInsertLocal(Tiered, BlockIndex, BlockSubRangeCount, LocalIndex, &Carry);
            break;
        }


        const QUIC_SUBRANGE NextCarry =
            *QuicRangeTieredGetBlockSlot(Tiered, BlockIndex, QUIC_RANGE_TIERED_BLOCK_CAPACITY - 1);
        QuicRangeTieredInsertLocal(
            Tiered,
            BlockIndex,
            QUIC_RANGE_TIERED_BLOCK_CAPACITY - 1,
            LocalIndex,
            &Carry);
        Carry = NextCarry;
        BlockIndex++;
        LocalIndex = 0;
    }


    Tiered->UsedLength++;
    return QuicRangeTieredGet(Tiered, Index);
}

_IRQL_requires_max_(DISPATCH_LEVEL)
void
QuicRangeTieredRemove(
    _Inout_ QUIC_RANGE_TIERED* Tiered,
    _In_ uint32_t Index,
    _In_ uint32_t Count
    )
{
    CXPLAT_DBG_ASSERT(Count > 0);
    CXPLAT_DBG_ASSERT(Index + Count <= Tiered->UsedLength);


    if (Count == 1) {
        QuicRangeTieredRemoveOne(Tiered, Index);
        QuicRangeTieredReleaseExcessBlocks(Tiered);
        return;
    }

    const uint32_t TailCount = Tiered->UsedLength - Index - Count;
    const uint64_t SingleRemoveEstimate =
        (uint64_t)Count * (QUIC_RANGE_TIERED_BLOCK_CAPACITY / 2 + Tiered->ActiveBlockCount);

    if (SingleRemoveEstimate < TailCount) {

        for (uint32_t i = 0; i < Count; ++i) {
            QuicRangeTieredRemoveOne(Tiered, Index);
        }
        QuicRangeTieredReleaseExcessBlocks(Tiered);
        return;
    }


    for (uint32_t i = 0; i < TailCount; ++i) {
        *QuicRangeTieredGet(Tiered, Index + i) =
            *QuicRangeTieredGet(Tiered, Index + Count + i);
    }
    Tiered->UsedLength -= Count;
    Tiered->ActiveBlockCount = QuicRangeTieredGetRequiredBlockCount(Tiered->UsedLength);
    QuicRangeTieredReleaseExcessBlocks(Tiered);
}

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
    )
{
    *NewTiered = NULL;
    CXPLAT_DBG_ASSERT(Index <= InitialLength);
    CXPLAT_DBG_ASSERT(InitialLength == QUIC_RANGE_TIERED_BLOCK_CAPACITY);
    CXPLAT_DBG_ASSERT(InitialBlock != NULL);

    const uint32_t RequiredBlockCount = QuicRangeTieredGetRequiredBlockCount(InitialLength + 1);
    CXPLAT_DBG_ASSERT(RequiredBlockCount == 2);

    CXPLAT_DBG_ASSERT(QuicRangeTieredCanPromote(MaxAllocSize));


    QUIC_RANGE_TIERED* Tiered = CXPLAT_ALLOC_NONPAGED(sizeof(QUIC_RANGE_TIERED), QUIC_POOL_RANGE);
    if (Tiered == NULL) {
        QuicTraceEvent(
            AllocFailure,
            "Allocation of '%s' failed. (%llu bytes)",
            "tiered range directory",
            (unsigned long long)sizeof(QUIC_RANGE_TIERED));
        return NULL;
    }
    CxPlatZeroMemory(Tiered, sizeof(*Tiered));

    Tiered->MaxBlockCount = (uint16_t)CXPLAT_MIN(
        (MaxAllocSize - (uint32_t)sizeof(*Tiered)) / QUIC_RANGE_TIERED_BLOCK_BYTES,
        QUIC_RANGE_TIERED_DIRECTORY_CAPACITY);
    if (Tiered->MaxBlockCount < RequiredBlockCount) {
        CXPLAT_FREE(Tiered, QUIC_POOL_RANGE);
        return NULL;
    }


    Tiered->Blocks[0] = InitialBlock;
    Tiered->UsedLength = InitialLength;
    Tiered->ActiveBlockCount = 1;
    Tiered->AllocatedBlockCount = 1;


    if (!QuicRangeTieredEnsureActiveBlocks(Tiered, RequiredBlockCount)) {

        CXPLAT_FREE(Tiered, QUIC_POOL_RANGE);
        return NULL;
    }


    QUIC_SUBRANGE* const Inserted = QuicRangeTieredInsert(Tiered, MaxAllocSize, Index, Low, Count);
    CXPLAT_FRE_ASSERT(Inserted != NULL);


    *NewTiered = Tiered;
    return Inserted;
}

_IRQL_requires_max_(DISPATCH_LEVEL)
void
QuicRangeTieredUninitialize(
    _In_ QUIC_RANGE_TIERED* Tiered
    )
{
    QuicRangeTieredFreeStorage(Tiered);
}

uint32_t
QuicRangeTieredGetAllocatedBytes(
    _In_ const QUIC_RANGE_TIERED* Tiered
    )
{
    return (uint32_t)sizeof(*Tiered) +
        (uint32_t)Tiered->AllocatedBlockCount * (uint32_t)QUIC_RANGE_TIERED_BLOCK_BYTES;
}

uint32_t
QuicRangeTieredGetCapacity(
    _In_ const QUIC_RANGE_TIERED* Tiered
    )
{
    return (uint32_t)Tiered->MaxBlockCount * QUIC_RANGE_TIERED_BLOCK_CAPACITY;
}

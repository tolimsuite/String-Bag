#pragma once

#include "range_array.h"
#include "range_tiered.h"

#if defined(__cplusplus)
extern "C" {
#endif

#define QUIC_RANGE_NO_MAX_ALLOC_SIZE    UINT32_MAX
#define QUIC_RANGE_USE_BINARY_SEARCH    1

typedef struct QUIC_RANGE_SEARCH_KEY {

    uint64_t Low;
    uint64_t High;

} QUIC_RANGE_SEARCH_KEY;

typedef uint8_t QUIC_RANGE_MODE;
typedef uint8_t QUIC_RANGE_MODE_MASK;

enum QUIC_RANGE_MODE_VALUE {

    QUIC_RANGE_MODE_NONE =   0x00U,
    QUIC_RANGE_MODE_ARRAY =  0x01U,
    QUIC_RANGE_MODE_TIERED = 0x02U

};

typedef struct QUIC_RANGE {




    union {
        QUIC_RANGE_ARRAY Array;
        QUIC_RANGE_TIERED* Tiered;
    };




    _Field_range_(sizeof(QUIC_SUBRANGE), sizeof(QUIC_SUBRANGE) * QUIC_MAX_RANGE_ALLOC_SIZE)
    uint32_t MaxAllocSize;




    QUIC_RANGE_MODE Mode;




    QUIC_RANGE_MODE_MASK AllowedModes;

} QUIC_RANGE;




QUIC_INLINE
BOOLEAN
QuicRangeIsInitialized(
    _In_ const QUIC_RANGE* Range
    )
{
    if (Range->Mode == QUIC_RANGE_MODE_ARRAY) {
        return Range->Array.SubRanges != NULL;
    }
    if (Range->Mode == QUIC_RANGE_MODE_TIERED) {
        return Range->Tiered != NULL;
    }
    return FALSE;
}




QUIC_INLINE
uint32_t
QuicRangeSize(
    _In_ const QUIC_RANGE * const Range
    )
{
    return
        Range->Mode == QUIC_RANGE_MODE_TIERED ?
            QuicRangeTieredSize(Range->Tiered) :
            QuicRangeArraySize(&Range->Array);
}




QUIC_INLINE
QUIC_SUBRANGE*
QuicRangeGet(
    _In_ const QUIC_RANGE * const Range,
    _In_ uint32_t Index
    )
{

    if (Range->Mode == QUIC_RANGE_MODE_TIERED) {
        return QuicRangeTieredGet(Range->Tiered, Index);
    }
    return QuicRangeArrayGet(&Range->Array, Index);
}





QUIC_INLINE
QUIC_SUBRANGE*
QuicRangeGetSafe(
    _In_ const QUIC_RANGE * const Range,
    _In_ uint32_t Index
    )
{
    return Index < QuicRangeSize(Range) ? QuicRangeGet(Range, Index) : NULL;
}






QUIC_INLINE
int
QuicRangeCompare(
    const QUIC_RANGE_SEARCH_KEY* Key,
    const QUIC_SUBRANGE* Sub
    )
{
    if (Key->High < Sub->Low) {
        return -1;
    }
    if (QuicRangeGetHigh(Sub) < Key->Low) {
        return 1;
    }
    return 0;
}








#define IS_FIND_INDEX(i)                (i >= 0)
#define IS_INSERT_INDEX(i)              (i < 0)
#define FIND_INDEX_TO_INSERT_INDEX(i)   (-((int)(i)) - 1)
#define INSERT_INDEX_TO_FIND_INDEX(i)   (uint32_t)(-((i) + 1))

#if QUIC_RANGE_USE_BINARY_SEARCH







QUIC_INLINE
int
QuicRangeSearch(
    _In_ const QUIC_RANGE* Range,
    _In_ const QUIC_RANGE_SEARCH_KEY* Key
    )
{
    uint32_t Num = QuicRangeSize(Range);
    uint32_t Lo = 0;
    uint32_t Hi = Num - 1;
    uint32_t Mid = 0;
    int Result = 0;

    while (Lo <= Hi) {
        uint32_t Half;
        if ((Half = Num / 2) != 0) {
            Mid = Lo + ((Num & 1) ? Half : (Half - 1));
            if ((Result = QuicRangeCompare(Key, QuicRangeGet(Range, Mid))) == 0) {
                return (int)Mid;
            } else if (Result < 0) {
                Hi = Mid - 1;
                Num = (Num & 1) ? Half : Half-1;
            } else {
                Lo = Mid + 1;
                Num = Half;
            }
        } else if (Num) {
            if ((Result = QuicRangeCompare(Key, QuicRangeGet(Range, Lo))) == 0) {
                return (int)Lo;
            } else if (Result < 0) {
                return FIND_INDEX_TO_INSERT_INDEX(Lo);
            } else {
                return FIND_INDEX_TO_INSERT_INDEX(Lo + 1);
            }
        } else {
            break;
        }
    }

    return
        Result > 0 ?
            FIND_INDEX_TO_INSERT_INDEX(Mid + 1) :
            FIND_INDEX_TO_INSERT_INDEX(Mid);
}

#else






QUIC_INLINE
int
QuicRangeSearch(
    _In_ const QUIC_RANGE* Range,
    _In_ const QUIC_RANGE_SEARCH_KEY* Key
    )
{
    int Result;
    uint32_t i;
    for (i = QuicRangeSize(Range); i > 0; i--) {
        QUIC_SUBRANGE* Sub = QuicRangeGet(Range, i - 1);
        if ((Result = QuicRangeCompare(Key, Sub)) == 0) {
            return (int)(i - 1);
        } else if (Result > 0) {
            break;
        }
    }
    return FIND_INDEX_TO_INSERT_INDEX(i);
}

#endif





QUIC_INLINE
uint32_t
QuicRangeFindContainingOrNext(
    _In_ const QUIC_RANGE* Range,
    _In_ uint64_t Value
    )
{
    const QUIC_RANGE_SEARCH_KEY Key = {Value, Value};
    const int Result = QuicRangeSearch(Range, &Key);

    return
        IS_FIND_INDEX(Result) ?
            (uint32_t)Result :
            INSERT_INDEX_TO_FIND_INDEX(Result);
}

_IRQL_requires_max_(DISPATCH_LEVEL)
void
QuicRangeInitialize(
    _In_ uint32_t MaxAllocSize,
    _In_ QUIC_RANGE_MODE_MASK AllowedModes,
    _Out_ QUIC_RANGE* Range
    );

_IRQL_requires_max_(DISPATCH_LEVEL)
void
QuicRangeUninitialize(
    _In_ QUIC_RANGE* Range
    );




_IRQL_requires_max_(DISPATCH_LEVEL)
void
QuicRangeReset(
    _Inout_ QUIC_RANGE* Range
    );









_IRQL_requires_max_(DISPATCH_LEVEL)
_Success_(return != FALSE)
BOOLEAN
QuicRangeGetRange(
    _In_ QUIC_RANGE* Range,
    _In_ uint64_t Low,
    _Out_ uint64_t* Count,
    _Out_ BOOLEAN* IsLastRange
    );







_IRQL_requires_max_(DISPATCH_LEVEL)
_Success_(return != FALSE)
BOOLEAN
QuicRangeAddValue(
    _Inout_ QUIC_RANGE* Range,
    _In_ uint64_t Value
    );







_IRQL_requires_max_(DISPATCH_LEVEL)
_Success_(return != NULL)
QUIC_SUBRANGE*
QuicRangeAddRange(
    _Inout_ QUIC_RANGE* Range,
    _In_ uint64_t LowValue,
    _In_ uint64_t Count,
    _Out_ BOOLEAN* RangeUpdated
    );








_IRQL_requires_max_(DISPATCH_LEVEL)
BOOLEAN
QuicRangeRemoveSubranges(
    _Inout_ QUIC_RANGE* Range,
    _In_ uint32_t Index,
    _In_ uint32_t Count
    );




_IRQL_requires_max_(DISPATCH_LEVEL)
void
QuicRangeSetMin(
    _Inout_ QUIC_RANGE* Range,
    _In_ uint64_t Low
    );






_IRQL_requires_max_(DISPATCH_LEVEL)
uint64_t
QuicRangeGetMin(
    _In_ QUIC_RANGE* Range
    );





_IRQL_requires_max_(DISPATCH_LEVEL)
_Success_(return != FALSE)
BOOLEAN
QuicRangeGetMinSafe(
    _In_ QUIC_RANGE* Range,
    _Out_ uint64_t* Value
    );






_IRQL_requires_max_(DISPATCH_LEVEL)
uint64_t
QuicRangeGetMax(
    _In_ QUIC_RANGE* Range
    );





_IRQL_requires_max_(DISPATCH_LEVEL)
_Success_(return != FALSE)
BOOLEAN
QuicRangeGetMaxSafe(
    _In_ QUIC_RANGE* Range,
    _Out_ uint64_t* Value
    );

#if defined(__cplusplus)
}
#endif

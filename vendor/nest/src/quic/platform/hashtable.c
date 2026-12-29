#include "platform_internal.h"
#ifdef QUIC_CLOG
#include "hashtable.c.clog.h"
#endif

#define CXPLAT_HASH_RESERVED_SIGNATURE 0




#define CXPLAT_HASH_ALT_SIGNATURE (CXPLAT_HASH_RESERVED_SIGNATURE + 1)





#define HT_FIRST_LEVEL_DIR_SIZE   16
#define HT_SECOND_LEVEL_DIR_SHIFT  7
#define HT_SECOND_LEVEL_DIR_MIN_SIZE (1 << HT_SECOND_LEVEL_DIR_SHIFT)










#define MAX_HASH_TABLE_SIZE \
    (((1 << HT_FIRST_LEVEL_DIR_SIZE) - 1) \
        * HT_SECOND_LEVEL_DIR_MIN_SIZE)

#define BASE_HASH_TABLE_SIZE HT_SECOND_LEVEL_DIR_MIN_SIZE

CXPLAT_STATIC_ASSERT(
    CXPLAT_HASH_MIN_SIZE == BASE_HASH_TABLE_SIZE,
    "Hash table sizes should match!");





#define CXPLAT_HASHTABLE_MAX_RESIZE_ATTEMPTS            1





#define CXPLAT_HASHTABLE_MAX_CHAIN_LENGTH               4





#define CXPLAT_HASHTABLE_MAX_EMPTY_BUCKET_PERCENTAGE    25

#if CXPLAT_HASHTABLE_CONTRACT_SUPPORT
uint32_t
CxPlatHashtableGetEmptyBuckets(
    _In_ const CXPLAT_HASHTABLE* HashTable
    )
{
    CXPLAT_DBG_ASSERT(HashTable->TableSize >= HashTable->NonEmptyBuckets);
    return HashTable->TableSize - HashTable->NonEmptyBuckets;
}

BOOLEAN
CxPlatHashTableContract(
    _Inout_ CXPLAT_HASHTABLE* HashTable
    );
#endif

BOOLEAN
CxPlatHashTableExpand(
    _Inout_ CXPLAT_HASHTABLE* HashTable
    );

#ifndef BitScanReverse
static
uint8_t
CxPlatBitScanReverse(
    _Out_ uint32_t *Index,
    _In_ uint32_t Mask
    )
{
    int ii = 0;

    if (Mask == 0 || Index == 0) {
        return 0;
    }

    for (ii = (sizeof(uint32_t) * 8); ii >= 0; --ii) {
        uint32_t TempMask = 1UL << ii;

        if ((Mask & TempMask) != 0) {
            *Index = ii;
            break;
        }
    }

    return (ii >= 0 ? (uint8_t)1 : (uint8_t)0);
}
#else
#define CxPlatBitScanReverse(A, B) BitScanReverse((ULONG*)A, (ULONG)B)
#endif

static
void
CxPlatComputeDirIndices(
    _In_range_(<, MAX_HASH_TABLE_SIZE)
    uint32_t BucketIndex,
    _Out_range_(<, HT_FIRST_LEVEL_DIR_SIZE)
    uint32_t* FirstLevelIndex,
    _Out_range_(<, (1 << (*FirstLevelIndex + HT_SECOND_LEVEL_DIR_SHIFT)))
    uint32_t* SecondLevelIndex
    )
{
    CXPLAT_DBG_ASSERT(BucketIndex < MAX_HASH_TABLE_SIZE);

    uint32_t AbsoluteIndex = BucketIndex + HT_SECOND_LEVEL_DIR_MIN_SIZE;
    CXPLAT_DBG_ASSERT(AbsoluteIndex != 0);






    CxPlatBitScanReverse(FirstLevelIndex, AbsoluteIndex);






    *SecondLevelIndex = (AbsoluteIndex ^ (1 << *FirstLevelIndex));






    *FirstLevelIndex -= HT_SECOND_LEVEL_DIR_SHIFT;

    CXPLAT_DBG_ASSERT(*FirstLevelIndex < HT_FIRST_LEVEL_DIR_SIZE);
}

_Ret_range_(>=, CXPLAT_HASH_MIN_SIZE)
static
uint32_t
CxPlatComputeSecondLevelDirSize(
    _In_range_(<, HT_FIRST_LEVEL_DIR_SIZE) uint32_t FirstLevelIndex
    )
{
    return (1 << (FirstLevelIndex + HT_SECOND_LEVEL_DIR_SHIFT));
}

static
void
CxPlatInitializeSecondLevelDir(
    _Out_writes_all_(NumberOfBucketsToInitialize) CXPLAT_LIST_ENTRY* SecondLevelDir,
    _In_ uint32_t NumberOfBucketsToInitialize
    )
{
    for (uint32_t i = 0; i < NumberOfBucketsToInitialize; i += 1) {
        CxPlatListInitializeHead(&SecondLevelDir[i]);
    }
}

static
CXPLAT_HASHTABLE_ENTRY*
CxPlatFlinkToHashEntry(
    _In_ CXPLAT_LIST_ENTRY* *FlinkPtr
    )
{
    return CXPLAT_CONTAINING_RECORD(FlinkPtr, CXPLAT_HASHTABLE_ENTRY, Linkage);
}

static
CXPLAT_LIST_ENTRY*
CxPlatGetChainHead(
    _In_ const CXPLAT_HASHTABLE* HashTable,
    _In_range_(<, HashTable->TableSize) uint32_t BucketIndex
    )
{
    uint32_t SecondLevelIndex;
    CXPLAT_LIST_ENTRY* SecondLevelDir;

    CXPLAT_DBG_ASSERT(BucketIndex < HashTable->TableSize);







    if (HashTable->TableSize <= HT_SECOND_LEVEL_DIR_MIN_SIZE) {
        SecondLevelDir = HashTable->SecondLevelDir;
        SecondLevelIndex = BucketIndex;

    } else {
        uint32_t FirstLevelIndex = 0;
        CxPlatComputeDirIndices(BucketIndex, &FirstLevelIndex, &SecondLevelIndex);
        SecondLevelDir = *(HashTable->FirstLevelDir + FirstLevelIndex);
    }

    CXPLAT_DBG_ASSERT(SecondLevelDir != NULL);

    return SecondLevelDir + SecondLevelIndex;
}

static
uint32_t
CxPlatGetBucketIndex(
    _In_ const CXPLAT_HASHTABLE* HashTable,
    _In_ uint64_t Signature
    )
{
    uint32_t BucketIndex = ((uint32_t)Signature) & HashTable->DivisorMask;
    if (BucketIndex < HashTable->Pivot) {
        BucketIndex = ((uint32_t)Signature) & ((HashTable->DivisorMask << 1) | 1);
    }
    return BucketIndex;
}

static
void
CxPlatPopulateContext(
    _In_ const CXPLAT_HASHTABLE* HashTable,
    _Out_ CXPLAT_HASHTABLE_LOOKUP_CONTEXT* Context,
    _In_ uint64_t Signature
    )
{



    uint32_t BucketIndex = CxPlatGetBucketIndex(HashTable, Signature);

    CXPLAT_LIST_ENTRY* BucketPtr = CxPlatGetChainHead(HashTable, BucketIndex);
    CXPLAT_DBG_ASSERT(NULL != BucketPtr);

    CXPLAT_LIST_ENTRY* CurEntry = BucketPtr;
    while (CurEntry->Flink != BucketPtr) {

        CXPLAT_LIST_ENTRY* NextEntry = CurEntry->Flink;
        CXPLAT_HASHTABLE_ENTRY* NextHashEntry = CxPlatFlinkToHashEntry(&NextEntry->Flink);

        if ((CXPLAT_HASH_RESERVED_SIGNATURE == NextHashEntry->Signature) ||
            (NextHashEntry->Signature < Signature)) {

            CurEntry = NextEntry;
            continue;
        }

        break;
    }





    Context->ChainHead = BucketPtr;
    Context->PrevLinkage = CurEntry;
    Context->Signature = Signature;
}

_Must_inspect_result_
_Success_(return != FALSE)
BOOLEAN
CxPlatHashtableInitialize(
    _Inout_ _When_(NULL == *HashTable, _At_(*HashTable, __drv_allocatesMem(Mem) _Post_notnull_))
        CXPLAT_HASHTABLE* *HashTable,
    _In_ uint32_t InitialSize
    )
{



    if (!IS_POWER_OF_TWO(InitialSize) ||
        (InitialSize > MAX_HASH_TABLE_SIZE) ||
        (InitialSize < BASE_HASH_TABLE_SIZE)) {
        return FALSE;
    }




    uint32_t LocalFlags = 0;
    CXPLAT_HASHTABLE* Table;
    if (*HashTable == NULL) {
        Table = CXPLAT_ALLOC_NONPAGED(sizeof(CXPLAT_HASHTABLE), QUIC_POOL_HASHTABLE);
        if (Table == NULL) {
            QuicTraceEvent(
                AllocFailure,
                "Allocation of '%s' failed. (%llu bytes)",
                "CXPLAT_HASHTABLE",
                sizeof(CXPLAT_HASHTABLE));
            return FALSE;
        }

        LocalFlags = CXPLAT_HASH_ALLOCATED_HEADER;

    } else {
        Table = *HashTable;
    }

    CxPlatZeroMemory(Table, sizeof(CXPLAT_HASHTABLE));
    Table->Flags = LocalFlags;
    Table->TableSize = InitialSize;
    Table->DivisorMask = Table->TableSize - 1;
    Table->Pivot = 0;





    if (Table->TableSize <= HT_SECOND_LEVEL_DIR_MIN_SIZE) {






        Table->SecondLevelDir =
            CXPLAT_ALLOC_NONPAGED(
                CxPlatComputeSecondLevelDirSize(0) * sizeof(CXPLAT_LIST_ENTRY),
                QUIC_POOL_HASHTABLE_MEMBER);
        if (Table->SecondLevelDir == NULL) {
            QuicTraceEvent(
                AllocFailure,
                "Allocation of '%s' failed. (%llu bytes)",
                "second level dir (0)",
                CxPlatComputeSecondLevelDirSize(0) * sizeof(CXPLAT_LIST_ENTRY));
            CxPlatHashtableUninitialize(Table);
            return FALSE;
        }

        CxPlatInitializeSecondLevelDir(Table->SecondLevelDir, Table->TableSize);

    } else {





        uint32_t FirstLevelIndex = 0, SecondLevelIndex = 0;
        CxPlatComputeDirIndices(
            (Table->TableSize - 1), &FirstLevelIndex, &SecondLevelIndex);

        Table->FirstLevelDir =
            CXPLAT_ALLOC_NONPAGED(
                sizeof(CXPLAT_LIST_ENTRY*) * HT_FIRST_LEVEL_DIR_SIZE,
                QUIC_POOL_HASHTABLE_MEMBER);
        if (Table->FirstLevelDir == NULL) {
            CxPlatHashtableUninitialize(Table);
            return FALSE;
        }

        CxPlatZeroMemory(Table->FirstLevelDir,
            sizeof(CXPLAT_LIST_ENTRY*) * HT_FIRST_LEVEL_DIR_SIZE);

        for (uint32_t i = 0; i <= FirstLevelIndex; i++) {

            Table->FirstLevelDir[i] =
                CXPLAT_ALLOC_NONPAGED(
                    CxPlatComputeSecondLevelDirSize(i) * sizeof(CXPLAT_LIST_ENTRY),
                    QUIC_POOL_HASHTABLE_MEMBER);
            if (Table->FirstLevelDir[i] == NULL) {
                QuicTraceEvent(
                    AllocFailure,
                    "Allocation of '%s' failed. (%llu bytes)",
                    "second level dir (i)",
                    CxPlatComputeSecondLevelDirSize(i) * sizeof(CXPLAT_LIST_ENTRY));
                CxPlatHashtableUninitialize(Table);
                return FALSE;
            }

            CxPlatInitializeSecondLevelDir(
                Table->FirstLevelDir[i],
                (i < FirstLevelIndex)
                    ? CxPlatComputeSecondLevelDirSize(i)
                    : (SecondLevelIndex + 1));
        }
    }

    *HashTable = Table;

    return TRUE;
}

void
CxPlatHashtableUninitialize(
    _In_
    _When_((HashTable->Flags & CXPLAT_HASH_ALLOCATED_HEADER), __drv_freesMem(Mem) _Post_invalid_)
    _At_(HashTable->Directory, __drv_freesMem(Mem) _Post_invalid_)
        CXPLAT_HASHTABLE* HashTable
    )
{
    CXPLAT_DBG_ASSERT(HashTable->NumEnumerators == 0);
    CXPLAT_DBG_ASSERT(HashTable->NumEntries == 0);

    if (HashTable->TableSize <= HT_SECOND_LEVEL_DIR_MIN_SIZE) {

        if (HashTable->SecondLevelDir != NULL) {
            CXPLAT_FREE(HashTable->SecondLevelDir, QUIC_POOL_HASHTABLE_MEMBER);
            HashTable->SecondLevelDir = NULL;
        }

    } else {

        if (HashTable->FirstLevelDir != NULL) {

#if DEBUG
            uint32_t largestFirstLevelIndex = 0, largestSecondLevelIndex = 0;
            CxPlatComputeDirIndices(
                (HashTable->TableSize - 1), &largestFirstLevelIndex, &largestSecondLevelIndex);
#endif

            uint32_t FirstLevelIndex;
            for (FirstLevelIndex = 0;
                 FirstLevelIndex < HT_FIRST_LEVEL_DIR_SIZE;
                 FirstLevelIndex++) {

                CXPLAT_LIST_ENTRY* SecondLevelDir =
                    HashTable->FirstLevelDir[FirstLevelIndex];
                if (NULL == SecondLevelDir) {
                    break;
                }

#if DEBUG
                uint32_t initializedBucketCountInSecondLevelDir =
                    (FirstLevelIndex < largestFirstLevelIndex)
                        ? CxPlatComputeSecondLevelDirSize(FirstLevelIndex)
                        : largestSecondLevelIndex+1;

                for (uint32_t SecondLevelIndex = 0;
                     SecondLevelIndex < initializedBucketCountInSecondLevelDir;
                     SecondLevelIndex++) {
                    CXPLAT_DBG_ASSERT(CxPlatListIsEmpty(&SecondLevelDir[SecondLevelIndex]));
                }
#endif

                CXPLAT_FREE(SecondLevelDir, QUIC_POOL_HASHTABLE_MEMBER);
            }

#if DEBUG
            for (; FirstLevelIndex < HT_FIRST_LEVEL_DIR_SIZE; FirstLevelIndex++) {
                CXPLAT_DBG_ASSERT(NULL == HashTable->FirstLevelDir[FirstLevelIndex]);
            }
#endif

            CXPLAT_FREE(HashTable->FirstLevelDir, QUIC_POOL_HASHTABLE_MEMBER);
            HashTable->FirstLevelDir = NULL;
        }
    }

    if (HashTable->Flags & CXPLAT_HASH_ALLOCATED_HEADER) {
        CXPLAT_FREE(HashTable, QUIC_POOL_HASHTABLE);
    }
}

void
CxPlatHashtableInsert(
    _In_ CXPLAT_HASHTABLE* HashTable,
    _In_ __drv_aliasesMem CXPLAT_HASHTABLE_ENTRY* Entry,
    _In_ uint64_t Signature,
    _Inout_opt_ CXPLAT_HASHTABLE_LOOKUP_CONTEXT* Context
    )
{
    CXPLAT_HASHTABLE_LOOKUP_CONTEXT LocalContext;
    CXPLAT_HASHTABLE_LOOKUP_CONTEXT* ContextPtr = NULL;

    if (Signature == CXPLAT_HASH_RESERVED_SIGNATURE) {
        Signature = CXPLAT_HASH_ALT_SIGNATURE;
    }

    Entry->Signature = Signature;

    HashTable->NumEntries++;

    if (Context == NULL) {

        CxPlatPopulateContext(HashTable, &LocalContext, Signature);
        ContextPtr = &LocalContext;

    } else {

        if (Context->ChainHead == NULL) {
            CxPlatPopulateContext(HashTable, Context, Signature);
        }

        CXPLAT_DBG_ASSERT(Signature == Context->Signature);
        ContextPtr = Context;
    }

    CXPLAT_DBG_ASSERT(ContextPtr->ChainHead != NULL);

    if (CxPlatListIsEmpty(ContextPtr->ChainHead)) {
        HashTable->NonEmptyBuckets++;
    }

    CxPlatListInsertHead(ContextPtr->PrevLinkage, &Entry->Linkage);




    if (HashTable->NumEntries > CXPLAT_HASHTABLE_MAX_CHAIN_LENGTH * HashTable->NonEmptyBuckets) {
        uint32_t RestructAttempts = CXPLAT_HASHTABLE_MAX_RESIZE_ATTEMPTS;
        do {
            if (!CxPlatHashTableExpand(HashTable)) {
                break;
            }

            RestructAttempts--;

        } while ((RestructAttempts > 0) &&
                 (HashTable->NumEntries > CXPLAT_HASHTABLE_MAX_CHAIN_LENGTH * HashTable->NonEmptyBuckets));
    }
}

void
CxPlatHashtableRemove(
    _In_ CXPLAT_HASHTABLE* HashTable,
    _In_ CXPLAT_HASHTABLE_ENTRY* Entry,
    _Inout_opt_ CXPLAT_HASHTABLE_LOOKUP_CONTEXT* Context
    )
{
    uint64_t Signature = Entry->Signature;

    CXPLAT_DBG_ASSERT(HashTable->NumEntries > 0);
    HashTable->NumEntries--;

    if (Entry->Linkage.Flink == Entry->Linkage.Blink) {



        CXPLAT_DBG_ASSERT (HashTable->NonEmptyBuckets > 0);
        HashTable->NonEmptyBuckets--;
    }

    CxPlatListEntryRemove(&Entry->Linkage);

    if (Context != NULL) {
        if (Context->ChainHead == NULL) {
            CxPlatPopulateContext(HashTable, Context, Signature);
        } else {
            CXPLAT_DBG_ASSERT(Signature == Context->Signature);
        }
    }

#if CXPLAT_HASHTABLE_CONTRACT_SUPPORT



    uint32_t EmptyBuckets = CxPlatHashtableGetEmptyBuckets(HashTable);
    if (EmptyBuckets >
        (CXPLAT_HASHTABLE_MAX_EMPTY_BUCKET_PERCENTAGE * HashTable->TableSize / 100)) {

        uint32_t RestructAttempts = CXPLAT_HASHTABLE_MAX_RESIZE_ATTEMPTS;
        do {
            if (!CxPlatHashTableContract(HashTable)) {
                break;
            }

            EmptyBuckets = RtlEmptyBucketsHashTable(HashTable);
            RestructAttempts--;

        } while ((RestructAttempts > 0) &&
                 (EmptyBuckets >
                  (CXPLAT_HASHTABLE_MAX_EMPTY_BUCKET_PERCENTAGE *
                   HashTable->TableSize / 100)));
    }
#endif
}

_Must_inspect_result_
CXPLAT_HASHTABLE_ENTRY*
CxPlatHashtableLookup(
    _In_ const CXPLAT_HASHTABLE* HashTable,
    _In_ uint64_t Signature,
    _Out_opt_ CXPLAT_HASHTABLE_LOOKUP_CONTEXT* Context
    )
{
    if (Signature == CXPLAT_HASH_RESERVED_SIGNATURE) {
        Signature = CXPLAT_HASH_ALT_SIGNATURE;
    }

    CXPLAT_HASHTABLE_LOOKUP_CONTEXT LocalContext;
    CXPLAT_HASHTABLE_LOOKUP_CONTEXT* ContextPtr =
        (Context != NULL) ? Context : &LocalContext;

    CxPlatPopulateContext(HashTable, ContextPtr, Signature);

    CXPLAT_LIST_ENTRY* CurEntry = ContextPtr->PrevLinkage->Flink;
    if (ContextPtr->ChainHead == CurEntry) {
        return NULL;
    }

    CXPLAT_HASHTABLE_ENTRY* CurHashEntry = CxPlatFlinkToHashEntry(&CurEntry->Flink);





    CXPLAT_DBG_ASSERT(CXPLAT_HASH_RESERVED_SIGNATURE != CurHashEntry->Signature);

    if (CurHashEntry->Signature == Signature) {
        return CurHashEntry;
    }

    return NULL;
}

_Must_inspect_result_
CXPLAT_HASHTABLE_ENTRY*
CxPlatHashtableLookupNext(
    _In_ const CXPLAT_HASHTABLE* HashTable,
    _Inout_ CXPLAT_HASHTABLE_LOOKUP_CONTEXT* Context
    )
{
    CXPLAT_DBG_ASSERT(NULL != Context);
    CXPLAT_DBG_ASSERT(NULL != Context->ChainHead);
    CXPLAT_DBG_ASSERT(Context->PrevLinkage->Flink != Context->ChainHead);




    CXPLAT_LIST_ENTRY* CurEntry = Context->PrevLinkage->Flink;
    CXPLAT_DBG_ASSERT(CurEntry != Context->ChainHead);
    CXPLAT_DBG_ASSERT(CXPLAT_HASH_RESERVED_SIGNATURE !=
           (CxPlatFlinkToHashEntry(&CurEntry->Flink)->Signature));




    if (CurEntry->Flink == Context->ChainHead) {
        return NULL;
    }

    CXPLAT_LIST_ENTRY* NextEntry;
    CXPLAT_HASHTABLE_ENTRY* NextHashEntry;
    if (HashTable->NumEnumerators == 0) {
        NextEntry = CurEntry->Flink;
        NextHashEntry = CxPlatFlinkToHashEntry(&NextEntry->Flink);
    } else {
        CXPLAT_DBG_ASSERT(CurEntry->Flink != Context->ChainHead);
        NextHashEntry = NULL;
        while (CurEntry->Flink != Context->ChainHead) {
            NextEntry = CurEntry->Flink;
            NextHashEntry = CxPlatFlinkToHashEntry(&NextEntry->Flink);

            if (CXPLAT_HASH_RESERVED_SIGNATURE != NextHashEntry->Signature) {
                break;
            }

            CurEntry = NextEntry;
        }
    }

    CXPLAT_DBG_ASSERT(NextHashEntry != NULL);
    if (NextHashEntry->Signature == Context->Signature) {
        Context->PrevLinkage = CurEntry;
        return NextHashEntry;
    }






    return NULL;
}

void
CxPlatHashtableEnumerateBegin(
    _In_ CXPLAT_HASHTABLE* HashTable,
    _Out_ CXPLAT_HASHTABLE_ENUMERATOR* Enumerator
    )
{
    CXPLAT_DBG_ASSERT(Enumerator != NULL);

    CXPLAT_HASHTABLE_LOOKUP_CONTEXT LocalContext;
    CxPlatPopulateContext(HashTable, &LocalContext, 0);
    HashTable->NumEnumerators++;

    if (CxPlatListIsEmpty(LocalContext.ChainHead)) {
        HashTable->NonEmptyBuckets++;
    }

    CxPlatListInsertHead(LocalContext.ChainHead, &(Enumerator->HashEntry.Linkage));
    Enumerator->BucketIndex = 0;
    Enumerator->ChainHead = LocalContext.ChainHead;
    Enumerator->HashEntry.Signature = CXPLAT_HASH_RESERVED_SIGNATURE;
}

_Must_inspect_result_
CXPLAT_HASHTABLE_ENTRY*
CxPlatHashtableEnumerateNext(
    _In_ CXPLAT_HASHTABLE* HashTable,
    _Inout_ CXPLAT_HASHTABLE_ENUMERATOR* Enumerator
    )
{
    CXPLAT_DBG_ASSERT(Enumerator != NULL);
    CXPLAT_DBG_ASSERT(Enumerator->ChainHead != NULL);
    CXPLAT_DBG_ASSERT(CXPLAT_HASH_RESERVED_SIGNATURE == Enumerator->HashEntry.Signature);





    for (uint32_t i = Enumerator->BucketIndex; i < HashTable->TableSize; i++) {

        CXPLAT_LIST_ENTRY* CurEntry, *ChainHead;
        if (i == Enumerator->BucketIndex) {



            CurEntry = &(Enumerator->HashEntry.Linkage);
            ChainHead = Enumerator->ChainHead;
        } else {



            ChainHead = CxPlatGetChainHead(HashTable, i);
            CurEntry = ChainHead;
        }

        while (CurEntry->Flink != ChainHead) {

            CXPLAT_LIST_ENTRY* NextEntry = CurEntry->Flink;
            CXPLAT_HASHTABLE_ENTRY* NextHashEntry = CxPlatFlinkToHashEntry(&NextEntry->Flink);
            if (CXPLAT_HASH_RESERVED_SIGNATURE != NextHashEntry->Signature) {
                CxPlatListEntryRemove(&(Enumerator->HashEntry.Linkage));

                CXPLAT_DBG_ASSERT(Enumerator->ChainHead != NULL);

                if (Enumerator->ChainHead != ChainHead) {
                    if (CxPlatListIsEmpty(Enumerator->ChainHead)) {
                        HashTable->NonEmptyBuckets--;
                    }

                    if (CxPlatListIsEmpty(ChainHead)) {
                        HashTable->NonEmptyBuckets++;
                    }
                }

                Enumerator->BucketIndex = i;
                Enumerator->ChainHead = ChainHead;

                CxPlatListInsertHead(NextEntry, &(Enumerator->HashEntry.Linkage));
                return NextHashEntry;
            }

            CurEntry = NextEntry;
        }
    }

    return NULL;
}

void
CxPlatHashtableEnumerateEnd(
    _In_ CXPLAT_HASHTABLE* HashTable,
    _Inout_ CXPLAT_HASHTABLE_ENUMERATOR* Enumerator
    )
{
    CXPLAT_DBG_ASSERT(Enumerator != NULL);
    CXPLAT_DBG_ASSERT(HashTable->NumEnumerators > 0);
    HashTable->NumEnumerators--;

    if (!CxPlatListIsEmpty(&(Enumerator->HashEntry.Linkage))) {
        CXPLAT_DBG_ASSERT(Enumerator->ChainHead != NULL);

        CxPlatListEntryRemove(&(Enumerator->HashEntry.Linkage));

        if (CxPlatListIsEmpty(Enumerator->ChainHead)) {
            CXPLAT_DBG_ASSERT(HashTable->NonEmptyBuckets > 0);
            HashTable->NonEmptyBuckets--;
        }
    }

    Enumerator->ChainHead = FALSE;
}

BOOLEAN
CxPlatHashTableExpand(
    _Inout_ CXPLAT_HASHTABLE* HashTable
    )
{



    if (HashTable->TableSize == MAX_HASH_TABLE_SIZE) {
        return FALSE;
    }

    if (HashTable->NumEnumerators > 0) {
        return FALSE;
    }

    CXPLAT_DBG_ASSERT(HashTable->TableSize < MAX_HASH_TABLE_SIZE);






    uint32_t FirstLevelIndex = 0, SecondLevelIndex;
    CxPlatComputeDirIndices(
        HashTable->TableSize, &FirstLevelIndex, &SecondLevelIndex);






    CXPLAT_LIST_ENTRY* SecondLevelDir;
    CXPLAT_LIST_ENTRY** FirstLevelDir;
    if (HT_SECOND_LEVEL_DIR_MIN_SIZE == HashTable->TableSize) {

        SecondLevelDir = HashTable->SecondLevelDir;
        FirstLevelDir =
            CXPLAT_ALLOC_NONPAGED(
                sizeof(CXPLAT_LIST_ENTRY*) * HT_FIRST_LEVEL_DIR_SIZE,
                QUIC_POOL_HASHTABLE_MEMBER);
        if (FirstLevelDir == NULL) {
            return FALSE;
        }

        CxPlatZeroMemory(FirstLevelDir,
                      sizeof(CXPLAT_LIST_ENTRY*) * HT_FIRST_LEVEL_DIR_SIZE);

        FirstLevelDir[0] = SecondLevelDir;

        HashTable->FirstLevelDir = FirstLevelDir;
    }

    CXPLAT_DBG_ASSERT(HashTable->FirstLevelDir != NULL);
    FirstLevelDir = HashTable->FirstLevelDir;
    SecondLevelDir = FirstLevelDir[FirstLevelIndex];

    if (SecondLevelDir == NULL) {




        SecondLevelDir =
            CXPLAT_ALLOC_NONPAGED(
                CxPlatComputeSecondLevelDirSize(FirstLevelIndex) * sizeof(CXPLAT_LIST_ENTRY),
                QUIC_POOL_HASHTABLE_MEMBER);
        if (NULL == SecondLevelDir) {






            if (HT_SECOND_LEVEL_DIR_MIN_SIZE == HashTable->TableSize) {

                CXPLAT_DBG_ASSERT(FirstLevelIndex == 1);

                HashTable->SecondLevelDir = FirstLevelDir[0];
                CXPLAT_FREE(FirstLevelDir, QUIC_POOL_HASHTABLE_MEMBER);
            }

            return FALSE;
        }

        FirstLevelDir[FirstLevelIndex] = SecondLevelDir;
    }

    HashTable->TableSize++;





    CXPLAT_LIST_ENTRY* ChainToBeSplit =
        CxPlatGetChainHead(HashTable, HashTable->Pivot);
    HashTable->Pivot++;

    CXPLAT_LIST_ENTRY* NewChain = &(SecondLevelDir[SecondLevelIndex]);
    CxPlatListInitializeHead(NewChain);

    if (!CxPlatListIsEmpty(ChainToBeSplit)) {

        CXPLAT_LIST_ENTRY* CurEntry = ChainToBeSplit;
        while (CurEntry->Flink != ChainToBeSplit) {

            CXPLAT_LIST_ENTRY* NextEntry = CurEntry->Flink;
            CXPLAT_HASHTABLE_ENTRY* NextHashEntry =
                CxPlatFlinkToHashEntry(&NextEntry->Flink);

            uint32_t BucketIndex =
                ((uint32_t)NextHashEntry->Signature) &
                ((HashTable->DivisorMask << 1) | 1);

            CXPLAT_DBG_ASSERT((BucketIndex == (HashTable->Pivot - 1)) ||
                   (BucketIndex == (HashTable->TableSize - 1)));

            if (BucketIndex == (HashTable->TableSize - 1)) {
                CxPlatListEntryRemove(NextEntry);
                CxPlatListInsertTail(NewChain, NextEntry);
                continue;
            }




            CurEntry = NextEntry;
        }

        if (!CxPlatListIsEmpty(NewChain)) {
            HashTable->NonEmptyBuckets++;
        }

        if (CxPlatListIsEmpty(ChainToBeSplit)) {
            CXPLAT_DBG_ASSERT(HashTable->NonEmptyBuckets > 0);
            HashTable->NonEmptyBuckets--;
        }
    }

    if (HashTable->Pivot == (HashTable->DivisorMask + 1)) {
        HashTable->DivisorMask = (HashTable->DivisorMask << 1) | 1;
        HashTable->Pivot = 0;




        CXPLAT_DBG_ASSERT(0 == (HashTable->TableSize & (HashTable->TableSize - 1)));
    }

    return TRUE;
}

#ifdef CXPLAT_HASHTABLE_CONTRACT_SUPPORT

BOOLEAN
CxPlatHashTableContract(
    _Inout_ CXPLAT_HASHTABLE* HashTable
    )
{



    CXPLAT_DBG_ASSERT(HashTable->TableSize >= BASE_HASH_TABLE_SIZE);

    if (HashTable->TableSize == BASE_HASH_TABLE_SIZE) {
        return FALSE;
    }

    if (HashTable->NumEnumerators > 0) {
        return FALSE;
    }





    if (HashTable->Pivot == 0) {
        HashTable->DivisorMask = HashTable->DivisorMask >> 1;
        HashTable->Pivot = HashTable->DivisorMask;
    } else {
        HashTable->Pivot--;
    }






    CXPLAT_LIST_ENTRY* ChainToBeMoved = CxPlatGetChainHead(HashTable, HashTable->TableSize - 1);
    CXPLAT_LIST_ENTRY* CombinedChain = CxPlatGetChainHead(HashTable, HashTable->Pivot);

    HashTable->TableSize--;

    CXPLAT_DBG_ASSERT(ChainToBeMoved != NULL);
    CXPLAT_DBG_ASSERT(CombinedChain != NULL);

    if (!CxPlatListIsEmpty(ChainToBeMoved) && !CxPlatListIsEmpty(CombinedChain)) {




        CXPLAT_DBG_ASSERT(HashTable->NonEmptyBuckets > 0);
        HashTable->NonEmptyBuckets--;
    }

    CXPLAT_LIST_ENTRY* CurEntry = CombinedChain;
    while (!CxPlatListIsEmpty(ChainToBeMoved)) {

        CXPLAT_LIST_ENTRY* EntryToBeMoved = CxPlatListRemoveHead(ChainToBeMoved);
        CXPLAT_HASHTABLE_ENTRY* HashEntryToBeMoved =
            CxPlatFlinkToHashEntry(&EntryToBeMoved->Flink);

        while (CurEntry->Flink != CombinedChain) {

            CXPLAT_LIST_ENTRY* NextEntry = CurEntry->Flink;
            CXPLAT_HASHTABLE_ENTRY* NextHashEntry =
                CxPlatFlinkToHashEntry(&NextEntry->Flink);

            if (NextHashEntry->Signature >= HashEntryToBeMoved->Signature) {
                break;
            }

            CurEntry = NextEntry;
        }

        CxPlatListInsertHead(CurEntry, &(HashEntryToBeMoved->Linkage));
    }





    uint32_t FirstLevelIndex = 0, SecondLevelIndex;
    CxPlatComputeDirIndices(
        HashTable->TableSize, &FirstLevelIndex, &SecondLevelIndex);

    if (SecondLevelIndex == 0) {

        CXPLAT_LIST_ENTRY** FirstLevelDir = HashTable->FirstLevelDir;
        CXPLAT_LIST_ENTRY* SecondLevelDir = FirstLevelDir[FirstLevelIndex];

        CXPLAT_FREE(SecondLevelDir, QUIC_POOL_HASHTABLE_MEMBER);
        FirstLevelDir[FirstLevelIndex] = NULL;





        if (HT_SECOND_LEVEL_DIR_MIN_SIZE == HashTable->TableSize) {
            HashTable->SecondLevelDir = FirstLevelDir[0];
            CXPLAT_FREE(FirstLevelDir, QUIC_POOL_HASHTABLE_MEMBER);
        }
    }

    return TRUE;
}

#endif

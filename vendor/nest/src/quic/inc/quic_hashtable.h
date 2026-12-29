#pragma once

#if defined(__cplusplus)
extern "C" {
#endif

#pragma warning(disable:4201)

#define CXPLAT_HASH_ALLOCATED_HEADER 0x00000001

#define CXPLAT_HASH_MIN_SIZE 128

typedef struct CXPLAT_HASHTABLE_ENTRY {
    CXPLAT_LIST_ENTRY Linkage;
    uint64_t Signature;
} CXPLAT_HASHTABLE_ENTRY;

typedef struct CXPLAT_HASHTABLE_LOOKUP_CONTEXT {

















    CXPLAT_LIST_ENTRY* ChainHead;
    CXPLAT_LIST_ENTRY* PrevLinkage;
    uint64_t Signature;
} CXPLAT_HASHTABLE_LOOKUP_CONTEXT;

typedef struct CXPLAT_HASHTABLE_ENUMERATOR {
    union {
       CXPLAT_HASHTABLE_ENTRY HashEntry;
       CXPLAT_LIST_ENTRY* CurEntry;
    };
    CXPLAT_LIST_ENTRY* ChainHead;
    uint32_t BucketIndex;
} CXPLAT_HASHTABLE_ENUMERATOR;

typedef struct CXPLAT_HASHTABLE {


    uint32_t Flags;


    uint32_t TableSize;
    uint32_t Pivot;
    uint32_t DivisorMask;


    uint32_t NumEntries;
    uint32_t NonEmptyBuckets;
    uint32_t NumEnumerators;


    union {
        void* Directory;
        CXPLAT_LIST_ENTRY* SecondLevelDir;
        CXPLAT_LIST_ENTRY** FirstLevelDir;
    };

} CXPLAT_HASHTABLE;

_Must_inspect_result_
_Success_(return != FALSE)
BOOLEAN
CxPlatHashtableInitialize(
    _Inout_ _When_(NULL == *HashTable, _At_(*HashTable, __drv_allocatesMem(Mem) _Post_notnull_))
        CXPLAT_HASHTABLE** HashTable,
    _In_ uint32_t InitialSize
    );

QUIC_INLINE
_Must_inspect_result_
_Success_(return != FALSE)
BOOLEAN
CxPlatHashtableInitializeEx(
    _Inout_ CXPLAT_HASHTABLE* HashTable,
    _In_ uint32_t InitialSize
    )
{
    return CxPlatHashtableInitialize(&HashTable, InitialSize);
}

void
CxPlatHashtableUninitialize(
    _In_
    _When_((HashTable->Flags & CXPLAT_HASH_ALLOCATED_HEADER), __drv_freesMem(Mem) _Post_invalid_)
    _At_(HashTable->Directory, __drv_freesMem(Mem) _Post_invalid_)
        CXPLAT_HASHTABLE* HashTable
    );

void
CxPlatHashtableInsert(
    _In_ CXPLAT_HASHTABLE* HashTable,
    _In_ __drv_aliasesMem CXPLAT_HASHTABLE_ENTRY* Entry,
    _In_ uint64_t Signature,
    _Inout_opt_ CXPLAT_HASHTABLE_LOOKUP_CONTEXT* Context
    );

void
CxPlatHashtableRemove(
    _In_ CXPLAT_HASHTABLE* HashTable,
    _In_ CXPLAT_HASHTABLE_ENTRY* Entry,
    _Inout_opt_ CXPLAT_HASHTABLE_LOOKUP_CONTEXT* Context
    );

_Must_inspect_result_
CXPLAT_HASHTABLE_ENTRY*
CxPlatHashtableLookup(
    _In_ const CXPLAT_HASHTABLE* HashTable,
    _In_ uint64_t Signature,
    _Out_opt_ CXPLAT_HASHTABLE_LOOKUP_CONTEXT* Context
    );

_Must_inspect_result_
CXPLAT_HASHTABLE_ENTRY*
CxPlatHashtableLookupNext(
    _In_ const CXPLAT_HASHTABLE* HashTable,
    _Inout_ CXPLAT_HASHTABLE_LOOKUP_CONTEXT* Context
    );

void
CxPlatHashtableEnumerateBegin(
    _In_ CXPLAT_HASHTABLE* HashTable,
    _Out_ CXPLAT_HASHTABLE_ENUMERATOR* Enumerator
    );

_Must_inspect_result_
CXPLAT_HASHTABLE_ENTRY*
CxPlatHashtableEnumerateNext(
    _In_ CXPLAT_HASHTABLE* HashTable,
    _Inout_ CXPLAT_HASHTABLE_ENUMERATOR* Enumerator
    );

void
CxPlatHashtableEnumerateEnd(
    _In_ CXPLAT_HASHTABLE* HashTable,
    _Inout_ CXPLAT_HASHTABLE_ENUMERATOR* Enumerator
    );




QUIC_INLINE
QUIC_NO_SANITIZE("unsigned-integer-overflow")
uint32_t
CxPlatHashSimple(
    _In_ uint16_t Length,
    _In_reads_(Length)
        const uint8_t* const Buffer
    )
{
    uint32_t Hash = 5387;
    for (uint16_t i = 0; i < Length; ++i) {
        Hash = ((Hash << 5) - Hash) + Buffer[i];
    }
    return Hash;
}

#if defined(__cplusplus)
}
#endif

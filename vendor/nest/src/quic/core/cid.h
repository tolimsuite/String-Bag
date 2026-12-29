


#define QUIC_MAX_CID_SID_LENGTH                 5





#define QUIC_CID_PID_LENGTH                     2





#define QUIC_CID_PAYLOAD_LENGTH                 7




#define QUIC_CID_MIN_RANDOM_BYTES               4




#define QUIC_MAX_CIBIR_LENGTH                   6




#define QUIC_CID_MIN_LENGTH \
    (QUIC_CID_PID_LENGTH + QUIC_CID_PAYLOAD_LENGTH)




#define QUIC_CID_MAX_LENGTH \
    (QUIC_MAX_CID_SID_LENGTH + \
     QUIC_CID_PID_LENGTH + \
     QUIC_CID_PAYLOAD_LENGTH)

CXPLAT_STATIC_ASSERT(
    QUIC_CID_MIN_LENGTH >= QUIC_MIN_INITIAL_CONNECTION_ID_LENGTH,
    "MsQuic CID length must be at least the minimum initial length");

CXPLAT_STATIC_ASSERT(
    QUIC_CID_MAX_LENGTH <= QUIC_MAX_CONNECTION_ID_LENGTH_V1,
    "MsQuic CID length must fit in v1");






#define QUIC_CID_MAX_APP_PREFIX \
    (QUIC_CID_PAYLOAD_LENGTH - QUIC_CID_MIN_RANDOM_BYTES)





#define QUIC_CID_MAX_COLLISION_RETRY            8





typedef struct QUIC_CID {





    uint8_t IsInitial : 1;





    uint8_t NeedsToSend : 1;




    uint8_t Acknowledged : 1;




    uint8_t UsedLocally : 1;



    uint8_t UsedByPeer : 1;







    uint8_t Retired : 1;




    uint8_t HasResetToken : 1;



    uint8_t IsInLookupTable : 1;

    uint8_t Length;
    QUIC_VAR_INT SequenceNumber;
    _Field_size_bytes_(Length)
    uint8_t Data[0];

} QUIC_CID;

typedef struct QUIC_CID_LIST_ENTRY {

    CXPLAT_LIST_ENTRY Link;
    uint8_t ResetToken[QUIC_STATELESS_RESET_TOKEN_LENGTH];
#ifdef DEBUG



    uint32_t AssignedPathId;
#endif
    QUIC_CID CID;

} QUIC_CID_LIST_ENTRY;

#if DEBUG
QUIC_INLINE
void
QuicCidSetPath(
    _In_ const QUIC_PATH_SET* PathSet,
    _Inout_ QUIC_CID_LIST_ENTRY* Cid,
    _In_ const QUIC_PATH* Path
    )
{
    CXPLAT_DBG_ASSERT(!Cid->CID.Retired);
    CXPLAT_DBG_ASSERT(Cid->AssignedPathId == UINT32_MAX);
    Cid->AssignedPathId = Path->ID;
    for (int PathIdx = PathSet->Count - 1; PathIdx >= 0; PathIdx--) {
        if (Path->ID != PathSet->Paths[PathIdx].ID) {
            CXPLAT_DBG_ASSERT(PathSet->Paths[PathIdx].DestCid != Cid);
        }
    }
}

QUIC_INLINE
void
QuicCidValidateUnused(
    _In_ const QUIC_PATH_SET* PathSet,
    _In_ const QUIC_CID_LIST_ENTRY* Cid
    )
{
    for (int PathIdx = PathSet->Count - 1; PathIdx >= 0; PathIdx--) {
        CXPLAT_DBG_ASSERT(PathSet->Paths[PathIdx].DestCid != Cid);
    }
}

QUIC_INLINE
void
QuicPathValidate(
    _In_ const QUIC_PATH* Path
    )
{
    CXPLAT_DBG_ASSERT(
        Path->DestCid == NULL ||
        Path->DestCid->CID.Length == 0 ||
        (Path->DestCid->AssignedPathId == Path->ID &&
         Path->DestCid->CID.UsedLocally));
}
#else
#define QuicCidSetPath(PathSet, Cid, Path)
#define QuicCidValidateUnused(PathSet, Cid)
#define QuicPathValidate(Path) UNREFERENCED_PARAMETER(Path)
#endif

typedef struct QUIC_CID_HASH_ENTRY {

    CXPLAT_HASHTABLE_ENTRY Entry;
    CXPLAT_SLIST_ENTRY Link;
    QUIC_CONNECTION* Connection;
    QUIC_CID CID;

} QUIC_CID_HASH_ENTRY;





QUIC_INLINE
_Success_(return != NULL)
QUIC_CID_HASH_ENTRY*
QuicCidNewNullSource(
    _In_ QUIC_CONNECTION* Connection
    )
{
    QUIC_CID_HASH_ENTRY* Entry =
        (QUIC_CID_HASH_ENTRY*)CXPLAT_ALLOC_NONPAGED(
            sizeof(QUIC_CID_HASH_ENTRY),
            QUIC_POOL_CIDHASH);

    if (Entry != NULL) {
        Entry->Connection = Connection;
        CxPlatZeroMemory(&Entry->CID, sizeof(Entry->CID));
    }

    return Entry;
}




QUIC_INLINE
_Success_(return != NULL)
QUIC_CID_HASH_ENTRY*
QuicCidNewSource(
    _In_ QUIC_CONNECTION* Connection,
    _In_ uint8_t Length,
    _In_reads_(Length)
        const uint8_t* const Data
    )
{
    QUIC_CID_HASH_ENTRY* Entry =
        (QUIC_CID_HASH_ENTRY*)
        CXPLAT_ALLOC_NONPAGED(
            sizeof(QUIC_CID_HASH_ENTRY) +
            Length,
            QUIC_POOL_CIDHASH);

    if (Entry != NULL) {
        Entry->Connection = Connection;
        CxPlatZeroMemory(&Entry->CID, sizeof(Entry->CID));
        Entry->CID.Length = Length;
        if (Length != 0) {
            memcpy(Entry->CID.Data, Data, Length);
        }
    }

    return Entry;
}





QUIC_INLINE
_Success_(return != NULL)
QUIC_CID_LIST_ENTRY*
QuicCidNewRandomDestination(
    )
{
    QUIC_CID_LIST_ENTRY* Entry =
        (QUIC_CID_LIST_ENTRY*)
        CXPLAT_ALLOC_NONPAGED(
            sizeof(QUIC_CID_LIST_ENTRY) +
            QUIC_MIN_INITIAL_CONNECTION_ID_LENGTH,
            QUIC_POOL_CIDLIST);

    if (Entry != NULL) {
#ifdef DEBUG
        Entry->AssignedPathId = UINT32_MAX;
#endif
        CxPlatZeroMemory(&Entry->CID, sizeof(Entry->CID));
        Entry->CID.Length = QUIC_MIN_INITIAL_CONNECTION_ID_LENGTH;
        CxPlatRandom(QUIC_MIN_INITIAL_CONNECTION_ID_LENGTH, Entry->CID.Data);
    }

    return Entry;
}




QUIC_INLINE
_Success_(return != NULL)
QUIC_CID_LIST_ENTRY*
QuicCidNewDestination(
    _In_ uint8_t Length,
    _In_reads_(Length)
        const uint8_t* const Data
    )
{
    QUIC_CID_LIST_ENTRY* Entry =
        (QUIC_CID_LIST_ENTRY*)
        CXPLAT_ALLOC_NONPAGED(
            sizeof(QUIC_CID_LIST_ENTRY) +
            Length,
            QUIC_POOL_CIDLIST);

    if (Entry != NULL) {
#ifdef DEBUG
        Entry->AssignedPathId = UINT32_MAX;
#endif
        CxPlatZeroMemory(&Entry->CID, sizeof(Entry->CID));
        Entry->CID.Length = Length;
        if (Length != 0) {
            memcpy(Entry->CID.Data, Data, Length);
        }
    }

    return Entry;
}





typedef struct QUIC_CID_STR {
    char Buffer[2 * QUIC_MAX_CONNECTION_ID_LENGTH_INVARIANT + 1];
} QUIC_CID_STR;

QUIC_INLINE char QuicHalfByteToStr(uint8_t b)
{
    return b < 10 ? ('0' + b) : ('a' + b - 10);
}

QUIC_INLINE
QUIC_CID_STR
QuicCidBufToStr(
    _In_reads_(Length)
        const uint8_t* const Data,
    _In_ uint8_t Length
    )
{
    QUIC_CID_STR CidStr = { 0 };
    for (uint8_t i = 0; i < Length; i++) {
        CidStr.Buffer[i * 2] = QuicHalfByteToStr(Data[i] >> 4);
        CidStr.Buffer[i * 2 + 1] = QuicHalfByteToStr(Data[i] & 0xF);
    }
    CidStr.Buffer[Length * 2] = 0;
    return CidStr;
}

QUIC_INLINE
QUIC_CID_STR
QuicCidToStr(
    _In_ const QUIC_CID* const CID
    )
{
    return QuicCidBufToStr(CID->Data, CID->Length);
}

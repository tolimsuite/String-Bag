typedef struct QUIC_PARTITIONED_HASHTABLE QUIC_PARTITIONED_HASHTABLE;
typedef struct QUIC_STATELESS_CONTEXT QUIC_STATELESS_CONTEXT;





typedef struct QUIC_TOKEN_CONTENTS {
    struct {
        uint64_t IsNewToken : 1;
        uint64_t Timestamp  : 63;
    } Authenticated;
    struct {
        QUIC_ADDR RemoteAddress;
        uint8_t OrigConnId[QUIC_MAX_CONNECTION_ID_LENGTH_V1];
        uint8_t OrigConnIdLength;
    } Encrypted;
    uint8_t EncryptionTag[CXPLAT_ENCRYPTION_OVERHEAD];
} QUIC_TOKEN_CONTENTS;




typedef struct QUIC_RX_PACKET {

#ifdef __cplusplus
    struct CXPLAT_RECV_DATA _;
#else
    struct CXPLAT_RECV_DATA;
#endif




    uint64_t PacketId;




    uint64_t PacketNumber;





    uint64_t SendTimestamp;




    union {
        _Field_size_(AvailBufferLength)
        const uint8_t* AvailBuffer;
        const struct QUIC_HEADER_INVARIANT* Invariant;
        const struct QUIC_VERSION_NEGOTIATION_PACKET* VerNeg;
        const struct QUIC_LONG_HEADER_V1* LH;
        const struct QUIC_RETRY_PACKET_V1* Retry;
        const struct QUIC_SHORT_HEADER_V1* SH;
    };




    const uint8_t* DestCid;




    const uint8_t* SourceCid;




    uint16_t AvailBufferLength;




    uint16_t HeaderLength;




    uint16_t PayloadLength;




    uint8_t DestCidLen;
    uint8_t SourceCidLen;




    QUIC_PACKET_KEY_TYPE KeyType;

    union {
    uint32_t Flags;
    struct {



    BOOLEAN AssignedToConnection : 1;




    BOOLEAN ValidatedHeaderInv : 1;





    BOOLEAN IsShortHeader : 1;




    BOOLEAN ValidatedHeaderVer : 1;




    BOOLEAN ValidToken : 1;




    BOOLEAN PacketNumberSet : 1;




    BOOLEAN Encrypted : 1;




    BOOLEAN EncryptedWith0Rtt : 1;






    BOOLEAN ReleaseDeferred : 1;




    BOOLEAN CompletelyValid : 1;




    BOOLEAN NewLargestPacketNumber : 1;




    BOOLEAN HasNonProbingFrame : 1;
    };
    };

} QUIC_RX_PACKET;

typedef enum QUIC_BINDING_LOOKUP_TYPE {

    QUIC_BINDING_LOOKUP_SINGLE,
    QUIC_BINDING_LOOKUP_HASH,
    QUIC_BINDING_LOOKUP_MULTI_HASH

} QUIC_BINDING_LOOKUP_TYPE;





typedef struct QUIC_BINDING {




    CXPLAT_LIST_ENTRY Link;





    BOOLEAN Exclusive : 1;







    BOOLEAN ServerOwned : 1;





    BOOLEAN Connected : 1;







    BOOLEAN Partitioned : 1;




    uint32_t RefCount;




    uint32_t RandomReservedVersion;

#ifdef QUIC_COMPARTMENT_ID



    QUIC_COMPARTMENT_ID CompartmentId;
#endif




    uint16_t PartitionIndex;




    CXPLAT_SOCKET* Socket;




    CXPLAT_DISPATCH_RW_LOCK RwLock;




    CXPLAT_LIST_ENTRY Listeners;




    QUIC_LOOKUP Lookup;




    CXPLAT_DISPATCH_LOCK StatelessOperLock;
    CXPLAT_HASHTABLE StatelessOperTable;
    CXPLAT_LIST_ENTRY StatelessOperList;
    CXPLAT_POOL StatelessOperCtxPool;
    uint32_t StatelessOperCount;

    struct {

        struct {
            uint64_t DroppedPackets;
        } Recv;

    } Stats;

#if DEBUG



    CXPLAT_LIST_ENTRY DbgObjectLink;
#endif

} QUIC_BINDING;




CXPLAT_DATAPATH_RECEIVE_CALLBACK QuicBindingReceive;
CXPLAT_DATAPATH_UNREACHABLE_CALLBACK QuicBindingUnreachable;




_IRQL_requires_max_(PASSIVE_LEVEL)
QUIC_STATUS
QuicBindingInitialize(
    _In_ const CXPLAT_UDP_CONFIG* UdpConfig,
    _Outptr_ QUIC_BINDING** NewBinding
    );





_IRQL_requires_max_(PASSIVE_LEVEL)
void
QuicBindingUninitialize(
    _In_ QUIC_BINDING* Binding
    );




_IRQL_requires_max_(DISPATCH_LEVEL)
void
QuicBindingTraceRundown(
    _In_ QUIC_BINDING* Binding
    );




_IRQL_requires_max_(DISPATCH_LEVEL)
void
QuicBindingGetLocalAddress(
    _In_ QUIC_BINDING* Binding,
    _Out_ QUIC_ADDR* Address
    );




_IRQL_requires_max_(DISPATCH_LEVEL)
void
QuicBindingGetRemoteAddress(
    _In_ QUIC_BINDING* Binding,
    _Out_ QUIC_ADDR* Address
    );




_IRQL_requires_max_(DISPATCH_LEVEL)
BOOLEAN
QuicBindingGetQtipEnabled(
    _In_ const QUIC_BINDING* Binding
    );





_IRQL_requires_max_(PASSIVE_LEVEL)
_Success_(return != NULL)
QUIC_LISTENER*
QuicBindingGetListener(
    _In_ QUIC_BINDING* Binding,
    _In_ QUIC_CONNECTION* Connection,
    _Inout_ QUIC_NEW_CONNECTION_INFO* Info
    );




_IRQL_requires_max_(PASSIVE_LEVEL)
QUIC_STATUS
QuicBindingRegisterListener(
    _In_ QUIC_BINDING* Binding,
    _In_ QUIC_LISTENER* Listener
    );




_IRQL_requires_max_(PASSIVE_LEVEL)
void
QuicBindingUnregisterListener(
    _In_ QUIC_BINDING* Binding,
    _In_ QUIC_LISTENER* Listener
    );




_IRQL_requires_max_(PASSIVE_LEVEL)
void
QuicBindingAcceptConnection(
    _In_ QUIC_BINDING* Binding,
    _In_ QUIC_CONNECTION* Connection,
    _In_ QUIC_NEW_CONNECTION_INFO* Info
    );





_IRQL_requires_max_(DISPATCH_LEVEL)
BOOLEAN
QuicBindingAddSourceConnectionID(
    _In_ QUIC_BINDING* Binding,
    _In_ QUIC_CID_HASH_ENTRY* SourceCid
    );




_IRQL_requires_max_(DISPATCH_LEVEL)
void
QuicBindingRemoveSourceConnectionID(
    _In_ QUIC_BINDING* Binding,
    _In_ QUIC_CID_HASH_ENTRY* SourceCid,
    _In_ CXPLAT_SLIST_ENTRY** Entry
    );




_IRQL_requires_max_(DISPATCH_LEVEL)
void
QuicBindingRemoveConnection(
    _In_ QUIC_BINDING* Binding,
    _In_ QUIC_CONNECTION* Connection
    );





_IRQL_requires_max_(DISPATCH_LEVEL)
void
QuicBindingMoveSourceConnectionIDs(
    _In_ QUIC_BINDING* BindingSrc,
    _In_ QUIC_BINDING* BindingDest,
    _In_ QUIC_CONNECTION* Connection
    );





_IRQL_requires_max_(DISPATCH_LEVEL)
void
QuicBindingOnConnectionHandshakeConfirmed(
    _In_ QUIC_BINDING* Binding,
    _In_ QUIC_CONNECTION* Connection
    );




_IRQL_requires_max_(DISPATCH_LEVEL)
BOOLEAN
QuicBindingQueueStatelessOperation(
    _In_ QUIC_BINDING* Binding,
    _In_ QUIC_OPERATION_TYPE OperType,
    _In_ QUIC_RX_PACKET* Packet
    );




_IRQL_requires_max_(PASSIVE_LEVEL)
void
QuicBindingProcessStatelessOperation(
    _In_ uint32_t OperationType,
    _In_ QUIC_STATELESS_CONTEXT* StatelessCtx
    );




_IRQL_requires_max_(PASSIVE_LEVEL)
void
QuicBindingReleaseStatelessOperation(
    _In_ QUIC_STATELESS_CONTEXT* StatelessCtx,
    _In_ BOOLEAN ReturnDatagram
    );





_IRQL_requires_max_(DISPATCH_LEVEL)
void
QuicBindingSend(
    _In_ QUIC_BINDING* Binding,
    _In_ QUIC_PARTITION* Partition,
    _In_ const CXPLAT_ROUTE* Route,
    _In_ CXPLAT_SEND_DATA* SendData,
    _In_ uint32_t BytesToSend,
    _In_ uint32_t DatagramsToSend
    );





_IRQL_requires_max_(DISPATCH_LEVEL)
void
QuicBindingHandleDosModeStateChange(
    _In_ QUIC_BINDING* Binding,
    _In_ BOOLEAN DosModeEnabled
    );




QUIC_INLINE
_IRQL_requires_max_(DISPATCH_LEVEL)
BOOLEAN
QuicRetryTokenDecrypt(
    _In_ const QUIC_RX_PACKET* const Packet,
    _In_reads_(sizeof(QUIC_TOKEN_CONTENTS))
        const uint8_t* TokenBuffer,
    _Out_ QUIC_TOKEN_CONTENTS* Token
    )
{
#ifdef __cplusplus
    QUIC_PARTITION* Partition = &MsQuicLib.Partitions[Packet->_.PartitionIndex % MsQuicLib.PartitionCount];
#else
    QUIC_PARTITION* Partition = &MsQuicLib.Partitions[Packet->PartitionIndex % MsQuicLib.PartitionCount];
#endif



    CxPlatCopyMemory(Token, TokenBuffer, sizeof(QUIC_TOKEN_CONTENTS));

    uint8_t Iv[CXPLAT_MAX_IV_LENGTH];
    if (MsQuicLib.CidTotalLength >= CXPLAT_IV_LENGTH) {
        CxPlatCopyMemory(Iv, Packet->DestCid, CXPLAT_IV_LENGTH);
        for (uint8_t i = CXPLAT_IV_LENGTH; i < MsQuicLib.CidTotalLength; ++i) {
            Iv[i % CXPLAT_IV_LENGTH] ^= Packet->DestCid[i];
        }
    } else {
        CxPlatZeroMemory(Iv, CXPLAT_IV_LENGTH);
        CxPlatCopyMemory(Iv, Packet->DestCid, MsQuicLib.CidTotalLength);
    }

    CxPlatDispatchLockAcquire(&Partition->StatelessRetryKeysLock);

    CXPLAT_KEY* StatelessRetryKey =
        QuicPartitionGetStatelessRetryKeyForTimestamp(
            Partition, (int64_t)Token->Authenticated.Timestamp);
    if (StatelessRetryKey == NULL) {
        CxPlatDispatchLockRelease(&Partition->StatelessRetryKeysLock);
        return FALSE;
    }

    uint64_t DecryptStart = CxPlatTimeUs64();
    QUIC_STATUS Status =
        CxPlatDecrypt(
            StatelessRetryKey,
            Iv,
            sizeof(Token->Authenticated),
            (uint8_t*) &Token->Authenticated,
            sizeof(Token->Encrypted) + sizeof(Token->EncryptionTag),
            (uint8_t*)&Token->Encrypted);
    QuicPerfCounterAdd(
        Partition,
        QUIC_PERF_COUNTER_DECRYPT_DURATION_US,
        (int64_t)CxPlatTimeDiff64(DecryptStart, CxPlatTimeUs64()));

    CxPlatDispatchLockRelease(&Partition->StatelessRetryKeysLock);
    return QUIC_SUCCEEDED(Status);
}

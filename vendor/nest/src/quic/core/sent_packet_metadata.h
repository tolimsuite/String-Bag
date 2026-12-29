


#define QUIC_MAX_FRAMES_PER_PACKET 12

typedef struct QUIC_STREAM QUIC_STREAM;

#define QUIC_SENT_FRAME_FLAG_STREAM_OPEN    0x01
#define QUIC_SENT_FRAME_FLAG_STREAM_FIN     0x02




typedef struct QUIC_SENT_FRAME_METADATA {

    union {
        struct {
            uint64_t LargestAckedPacketNumber;
        } ACK;
        struct {
            QUIC_STREAM* Stream;
        } RESET_STREAM;
        struct {
            QUIC_STREAM* Stream;
        } RELIABLE_RESET_STREAM;
        struct {
            QUIC_STREAM* Stream;
        } STOP_SENDING;
        struct {
            uint32_t Offset;
            uint16_t Length;
        } CRYPTO;
        struct {
            QUIC_STREAM* Stream;
        } STREAM;
        struct {
            QUIC_STREAM* Stream;
        } MAX_STREAM_DATA;
        struct {
            QUIC_STREAM* Stream;
        } STREAM_DATA_BLOCKED;
        struct {
            QUIC_VAR_INT Sequence;
        } NEW_CONNECTION_ID;
        struct {
            QUIC_VAR_INT Sequence;
        } RETIRE_CONNECTION_ID;
        struct {
            uint8_t Data[8];
        } PATH_CHALLENGE;
        struct {
            uint8_t Data[8];
        } PATH_RESPONSE;
        struct {
            void* ClientContext;
        } DATAGRAM;
        struct {
            QUIC_VAR_INT Sequence;
        } ACK_FREQUENCY;
    };








    uint64_t StreamOffset;
    uint16_t StreamLength;
    uint16_t Type;
    uint8_t Flags;

} QUIC_SENT_FRAME_METADATA;

typedef struct QUIC_SEND_PACKET_FLAGS {

    uint8_t KeyType                 : 2;
    BOOLEAN IsAckEliciting          : 1;
    BOOLEAN IsMtuProbe              : 1;
    BOOLEAN KeyPhase                : 1;
    BOOLEAN SuspectedLost           : 1;




    BOOLEAN IsAppLimited            : 1;
    BOOLEAN HasLastAckedPacketInfo  : 1;
    BOOLEAN EcnEctSet               : 1;
#if DEBUG
    BOOLEAN Freed                   : 1;
#endif

} QUIC_SEND_PACKET_FLAGS;




typedef struct LAST_ACKED_PACKET_INFO {




    uint64_t TotalBytesSent;





    uint64_t TotalBytesAcked;




    uint64_t SentTime;




    uint64_t AckTime;




    uint64_t AdjustedAckTime;


} LAST_ACKED_PACKET_INFO;




typedef struct QUIC_SENT_PACKET_METADATA {

    struct QUIC_SENT_PACKET_METADATA *Next;

    uint64_t PacketId;
    uint64_t PacketNumber;



    uint64_t TotalBytesSent;
    uint64_t SentTime;
    uint16_t PacketLength;
    uint32_t PathId;

    LAST_ACKED_PACKET_INFO LastAckedPacketInfo;




    QUIC_SEND_PACKET_FLAGS Flags;




    uint8_t FrameCount;
    QUIC_SENT_FRAME_METADATA Frames[0];

} QUIC_SENT_PACKET_METADATA;

#define SIZEOF_QUIC_SENT_PACKET_METADATA(FrameCount) \
    (sizeof(QUIC_SENT_PACKET_METADATA) + FrameCount * sizeof(QUIC_SENT_FRAME_METADATA))

_IRQL_requires_max_(DISPATCH_LEVEL)
QUIC_INLINE
uint8_t
QuicPacketTraceType(
    _In_ const QUIC_SENT_PACKET_METADATA* Metadata
    )
{
    return
        Metadata->Flags.KeyType == QUIC_PACKET_KEY_1_RTT ?
            QUIC_TRACE_PACKET_ONE_RTT : (Metadata->Flags.KeyType + 1);
}

void
QuicSentPacketMetadataReleaseFrames(
    _In_ QUIC_SENT_PACKET_METADATA* Metadata,
    _In_ QUIC_CONNECTION* Connection
    );




typedef union QUIC_MAX_SENT_PACKET_METADATA
{
    QUIC_SENT_PACKET_METADATA Metadata;
    uint8_t Raw[sizeof(QUIC_SENT_PACKET_METADATA) +
              sizeof(QUIC_SENT_FRAME_METADATA) * QUIC_MAX_FRAMES_PER_PACKET];

} QUIC_MAX_SENT_PACKET_METADATA;

CXPLAT_STATIC_ASSERT(
    sizeof(QUIC_MAX_SENT_PACKET_METADATA) < 512,
    "Max Send Packet Metadata should be small enough to be allocated on the stack");





typedef struct QUIC_SENT_PACKET_POOL {

    CXPLAT_POOL Pools[QUIC_MAX_FRAMES_PER_PACKET];

} QUIC_SENT_PACKET_POOL;

_IRQL_requires_max_(DISPATCH_LEVEL)
void
QuicSentPacketPoolInitialize(
    _Inout_ QUIC_SENT_PACKET_POOL* Pool
    );

_IRQL_requires_max_(DISPATCH_LEVEL)
void
QuicSentPacketPoolUninitialize(
    _In_ QUIC_SENT_PACKET_POOL* Pool
    );




_IRQL_requires_max_(DISPATCH_LEVEL)
QUIC_SENT_PACKET_METADATA*
QuicSentPacketPoolGetPacketMetadata(
    _In_ QUIC_SENT_PACKET_POOL* Pool,
    _In_ uint8_t FrameCount
    );




_IRQL_requires_max_(DISPATCH_LEVEL)
void
QuicSentPacketPoolReturnPacketMetadata(
    _In_ QUIC_SENT_PACKET_METADATA* Metadata,
    _In_ QUIC_CONNECTION* Connection
    );

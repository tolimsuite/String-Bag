#define SEND_PACKET_SHORT_HEADER_TYPE 0xff

QUIC_INLINE
uint8_t
QuicKeyTypeToPacketTypeV1(
    QUIC_PACKET_KEY_TYPE KeyType
    )
{
    switch (KeyType) {
    case QUIC_PACKET_KEY_INITIAL:      return QUIC_INITIAL_V1;
    case QUIC_PACKET_KEY_0_RTT:        return QUIC_0_RTT_PROTECTED_V1;
    case QUIC_PACKET_KEY_HANDSHAKE:    return QUIC_HANDSHAKE_V1;
    case QUIC_PACKET_KEY_1_RTT:
    default:                           return SEND_PACKET_SHORT_HEADER_TYPE;
    }
}

QUIC_INLINE
uint8_t
QuicKeyTypeToPacketTypeV2(
    QUIC_PACKET_KEY_TYPE KeyType
    )
{
    switch (KeyType) {
    case QUIC_PACKET_KEY_INITIAL:      return QUIC_INITIAL_V2;
    case QUIC_PACKET_KEY_0_RTT:        return QUIC_0_RTT_PROTECTED_V2;
    case QUIC_PACKET_KEY_HANDSHAKE:    return QUIC_HANDSHAKE_V2;
    case QUIC_PACKET_KEY_1_RTT:
    default:                           return SEND_PACKET_SHORT_HEADER_TYPE;
    }
}

QUIC_INLINE
QUIC_PACKET_KEY_TYPE
QuicPacketTypeToKeyTypeV1(
    uint8_t PacketType
    )
{
    switch (PacketType) {
    case QUIC_INITIAL_V1:
    case QUIC_RETRY_V1:            return QUIC_PACKET_KEY_INITIAL;
    case QUIC_HANDSHAKE_V1:        return QUIC_PACKET_KEY_HANDSHAKE;
    case QUIC_0_RTT_PROTECTED_V1:  return QUIC_PACKET_KEY_0_RTT;
    default:                       return QUIC_PACKET_KEY_1_RTT;
    }
}

QUIC_INLINE
QUIC_PACKET_KEY_TYPE
QuicPacketTypeToKeyTypeV2(
    uint8_t PacketType
    )
{
    switch (PacketType) {
    case QUIC_INITIAL_V2:
    case QUIC_RETRY_V2:            return QUIC_PACKET_KEY_INITIAL;
    case QUIC_HANDSHAKE_V2:        return QUIC_PACKET_KEY_HANDSHAKE;
    case QUIC_0_RTT_PROTECTED_V2:  return QUIC_PACKET_KEY_0_RTT;
    default:                       return QUIC_PACKET_KEY_1_RTT;
    }
}

QUIC_INLINE
uint8_t
QuicEncryptLevelToPacketTypeV1(
    QUIC_ENCRYPT_LEVEL Level
    )
{
    switch (Level) {
    case QUIC_ENCRYPT_LEVEL_INITIAL:    return QUIC_INITIAL_V1;
    case QUIC_ENCRYPT_LEVEL_HANDSHAKE:  return QUIC_HANDSHAKE_V1;
    case QUIC_ENCRYPT_LEVEL_1_RTT:
    default:                            return SEND_PACKET_SHORT_HEADER_TYPE;
    }
}

QUIC_INLINE
uint8_t
QuicEncryptLevelToPacketTypeV2(
    QUIC_ENCRYPT_LEVEL Level
    )
{
    switch (Level) {
    case QUIC_ENCRYPT_LEVEL_INITIAL:    return QUIC_INITIAL_V2;
    case QUIC_ENCRYPT_LEVEL_HANDSHAKE:  return QUIC_HANDSHAKE_V2;
    case QUIC_ENCRYPT_LEVEL_1_RTT:
    default:                            return SEND_PACKET_SHORT_HEADER_TYPE;
    }
}

QUIC_INLINE
QUIC_ENCRYPT_LEVEL
QuicPacketTypeToEncryptLevelV1(
    uint8_t PacketType
    )
{
    switch (PacketType) {
    case QUIC_INITIAL_V1:      return QUIC_ENCRYPT_LEVEL_INITIAL;
    case QUIC_HANDSHAKE_V1:    return QUIC_ENCRYPT_LEVEL_HANDSHAKE;
    default:                   return QUIC_ENCRYPT_LEVEL_1_RTT;
    }
}

QUIC_INLINE
QUIC_ENCRYPT_LEVEL
QuicPacketTypeToEncryptLevelV2(
    uint8_t PacketType
    )
{
    switch (PacketType) {
    case QUIC_INITIAL_V2:      return QUIC_ENCRYPT_LEVEL_INITIAL;
    case QUIC_HANDSHAKE_V2:    return QUIC_ENCRYPT_LEVEL_HANDSHAKE;
    default:                   return QUIC_ENCRYPT_LEVEL_1_RTT;
    }
}







#define QUIC_CONN_SEND_FLAG_ACK                     0x00000001U
#define QUIC_CONN_SEND_FLAG_CRYPTO                  0x00000002U
#define QUIC_CONN_SEND_FLAG_CONNECTION_CLOSE        0x00000004U
#define QUIC_CONN_SEND_FLAG_APPLICATION_CLOSE       0x00000008U
#define QUIC_CONN_SEND_FLAG_DATA_BLOCKED            0x00000010U
#define QUIC_CONN_SEND_FLAG_MAX_DATA                0x00000020U
#define QUIC_CONN_SEND_FLAG_MAX_STREAMS_BIDI        0x00000040U
#define QUIC_CONN_SEND_FLAG_MAX_STREAMS_UNI         0x00000080U
#define QUIC_CONN_SEND_FLAG_NEW_CONNECTION_ID       0x00000100U
#define QUIC_CONN_SEND_FLAG_RETIRE_CONNECTION_ID    0x00000200U
#define QUIC_CONN_SEND_FLAG_PATH_CHALLENGE          0x00000400U
#define QUIC_CONN_SEND_FLAG_PATH_RESPONSE           0x00000800U
#define QUIC_CONN_SEND_FLAG_PING                    0x00001000U
#define QUIC_CONN_SEND_FLAG_HANDSHAKE_DONE          0x00002000U
#define QUIC_CONN_SEND_FLAG_DATAGRAM                0x00004000U
#define QUIC_CONN_SEND_FLAG_ACK_FREQUENCY           0x00008000U
#define QUIC_CONN_SEND_FLAG_BIDI_STREAMS_BLOCKED    0x00010000U
#define QUIC_CONN_SEND_FLAG_UNI_STREAMS_BLOCKED     0x00020000U
#define QUIC_CONN_SEND_FLAG_DPLPMTUD                0x80000000U




#define QUIC_CONN_SEND_FLAGS_BYPASS_CC \
( \
    QUIC_CONN_SEND_FLAG_ACK | \
    QUIC_CONN_SEND_FLAG_CONNECTION_CLOSE | \
    QUIC_CONN_SEND_FLAG_APPLICATION_CLOSE \
)





#define QUIC_CONN_SEND_FLAG_CONN_CLOSED_MASK \
( \
    QUIC_CONN_SEND_FLAG_DATA_BLOCKED | \
    QUIC_CONN_SEND_FLAG_MAX_DATA | \
    QUIC_CONN_SEND_FLAG_MAX_STREAMS_BIDI | \
    QUIC_CONN_SEND_FLAG_MAX_STREAMS_UNI | \
    QUIC_CONN_SEND_FLAG_NEW_CONNECTION_ID | \
    QUIC_CONN_SEND_FLAG_RETIRE_CONNECTION_ID | \
    QUIC_CONN_SEND_FLAG_PATH_CHALLENGE | \
    QUIC_CONN_SEND_FLAG_PATH_RESPONSE | \
    QUIC_CONN_SEND_FLAG_PING | \
    QUIC_CONN_SEND_FLAG_DATAGRAM | \
    QUIC_CONN_SEND_FLAG_ACK_FREQUENCY | \
    QUIC_CONN_SEND_FLAG_DPLPMTUD | \
    QUIC_CONN_SEND_FLAG_BIDI_STREAMS_BLOCKED | \
    QUIC_CONN_SEND_FLAG_UNI_STREAMS_BLOCKED \
)




#define QUIC_CONN_SEND_FLAG_ALLOWED_HANDSHAKE \
( \
    QUIC_CONN_SEND_FLAG_ACK | \
    QUIC_CONN_SEND_FLAG_CRYPTO | \
    QUIC_CONN_SEND_FLAG_CONNECTION_CLOSE | \
    QUIC_CONN_SEND_FLAG_APPLICATION_CLOSE |  \
    QUIC_CONN_SEND_FLAG_PING \
)






#define QUIC_STREAM_SEND_FLAG_DATA_BLOCKED   0x0001U
#define QUIC_STREAM_SEND_FLAG_MAX_DATA       0x0002U
#define QUIC_STREAM_SEND_FLAG_SEND_ABORT     0x0004U
#define QUIC_STREAM_SEND_FLAG_RECV_ABORT     0x0008U
#define QUIC_STREAM_SEND_FLAG_DATA           0x0010U
#define QUIC_STREAM_SEND_FLAG_OPEN           0x0020U
#define QUIC_STREAM_SEND_FLAG_FIN            0x0040U
#define QUIC_STREAM_SEND_FLAG_RELIABLE_ABORT 0x0080U

#define QUIC_STREAM_SEND_FLAGS_ALL          0xFFFFU

#define QUIC_STREAM_SEND_FLAG_ALL_SEND_PATH \
( \
    QUIC_STREAM_SEND_FLAG_DATA_BLOCKED | \
    QUIC_STREAM_SEND_FLAG_RELIABLE_ABORT | \
    QUIC_STREAM_SEND_FLAG_DATA | \
    QUIC_STREAM_SEND_FLAG_OPEN | \
    QUIC_STREAM_SEND_FLAG_FIN \
)

QUIC_INLINE BOOLEAN HasStreamControlFrames(uint32_t Flags)
{
    return Flags &
        (QUIC_STREAM_SEND_FLAG_DATA_BLOCKED |
         QUIC_STREAM_SEND_FLAG_MAX_DATA |
         QUIC_STREAM_SEND_FLAG_SEND_ABORT |
         QUIC_STREAM_SEND_FLAG_RECV_ABORT |
         QUIC_STREAM_SEND_FLAG_RELIABLE_ABORT);
}

QUIC_INLINE BOOLEAN HasStreamDataFrames(uint32_t Flags)
{
    return Flags &
        (QUIC_STREAM_SEND_FLAG_DATA |
         QUIC_STREAM_SEND_FLAG_OPEN |
         QUIC_STREAM_SEND_FLAG_FIN);
}

typedef struct QUIC_SEND {




    BOOLEAN FlushOperationPending : 1;




    BOOLEAN DelayedAckTimerActive : 1;





    BOOLEAN LastFlushTimeValid : 1;




    BOOLEAN TailLossProbeNeeded : 1;




    BOOLEAN Uninitialized : 1;




    uint64_t NextPacketNumber;





    uint64_t SkippedPacketNumber;




    uint64_t NextSkippedPacketNumber;




    uint64_t LastFlushTime;





    uint64_t NumPacketsSentWithEct;




    uint64_t MaxData;




    uint64_t PeerMaxData;





    uint64_t OrderedStreamBytesReceived;





    uint64_t OrderedStreamBytesSent;






    uint64_t OrderedStreamBytesDeliveredAccumulator;




    uint32_t SendFlags;




    CXPLAT_LIST_ENTRY SendStreams;




    const uint8_t* InitialToken;




    uint16_t InitialTokenLength;

} QUIC_SEND;




typedef struct QUIC_FLOW_BLOCKED_TIMING_TRACKER {
    uint64_t CumulativeTimeUs;
    uint64_t LastStartTimeUs;
} QUIC_FLOW_BLOCKED_TIMING_TRACKER;

_IRQL_requires_max_(PASSIVE_LEVEL)
void
QuicSendInitialize(
    _Inout_ QUIC_SEND* Send,
    _In_ const QUIC_SETTINGS_INTERNAL* Settings
    );

_IRQL_requires_max_(PASSIVE_LEVEL)
void
QuicSendUninitialize(
    _In_ QUIC_SEND* Send
    );

#if DEBUG
_IRQL_requires_max_(DISPATCH_LEVEL)
void
QuicSendValidate(
    _In_ QUIC_SEND* Send
    );
#else
#define QuicSendValidate(Send)
#endif

_IRQL_requires_max_(PASSIVE_LEVEL)
void
QuicSendApplyNewSettings(
    _Inout_ QUIC_SEND* Send,
    _In_ const QUIC_SETTINGS_INTERNAL* Settings
    );

_IRQL_requires_max_(PASSIVE_LEVEL)
void
QuicSendReset(
    _In_ QUIC_SEND* Send
    );

typedef enum QUIC_SEND_FLUSH_REASON {
    REASON_CONNECTION_FLAGS,
    REASON_STREAM_FLAGS,
    REASON_PROBE,
    REASON_LOSS,
    REASON_ACK,
    REASON_TRANSPORT_PARAMETERS,
    REASON_CONGESTION_CONTROL,
    REASON_CONNECTION_FLOW_CONTROL,
    REASON_NEW_KEY,
    REASON_STREAM_FLOW_CONTROL,
    REASON_STREAM_ID_FLOW_CONTROL,
    REASON_AMP_PROTECTION,
    REASON_SCHEDULING,
    REASON_ROUTE_COMPLETION,
} QUIC_SEND_FLUSH_REASON;




_IRQL_requires_max_(DISPATCH_LEVEL)
void
QuicSendQueueFlush(
    _In_ QUIC_SEND* Send,
    _In_ QUIC_SEND_FLUSH_REASON Reason
    );




_IRQL_requires_max_(PASSIVE_LEVEL)
void
QuicSendQueueFlushForStream(
    _In_ QUIC_SEND* Send,
    _In_ QUIC_STREAM* Stream,
    _In_ BOOLEAN DelaySend
    );




_IRQL_requires_max_(PASSIVE_LEVEL)
void
QuicSendUpdateStreamPriority(
    _In_ QUIC_SEND* Send,
    _In_ QUIC_STREAM* Stream
    );





_IRQL_requires_max_(PASSIVE_LEVEL)
BOOLEAN
QuicSendFlush(
    _In_ QUIC_SEND* Send
    );




_IRQL_requires_max_(DISPATCH_LEVEL)
void
QuicSendStartDelayedAckTimer(
    _In_ QUIC_SEND* Send
    );




_IRQL_requires_max_(DISPATCH_LEVEL)
void
QuicSendProcessDelayedAckTimer(
    _In_ QUIC_SEND* Send
    );




_IRQL_requires_max_(DISPATCH_LEVEL)
void
QuicSendClear(
    _In_ QUIC_SEND* Send
    );





_IRQL_requires_max_(DISPATCH_LEVEL)
BOOLEAN
QuicSendSetSendFlag(
    _In_ QUIC_SEND* Send,
    _In_ uint32_t SendFlag
    );




_IRQL_requires_max_(DISPATCH_LEVEL)
void
QuicSendClearSendFlag(
    _In_ QUIC_SEND* Send,
    _In_ uint32_t SendFlag
    );




_IRQL_requires_max_(DISPATCH_LEVEL)
void
QuicSendUpdateAckState(
    _In_ QUIC_SEND* Send
    );





_IRQL_requires_max_(PASSIVE_LEVEL)
BOOLEAN
QuicSendSetStreamSendFlag(
    _In_ QUIC_SEND* Send,
    _In_ QUIC_STREAM* Stream,
    _In_ uint32_t SendFlag,
    _In_ BOOLEAN DelaySend
    );





_IRQL_requires_max_(PASSIVE_LEVEL)
void
QuicSendClearStreamSendFlag(
    _In_ QUIC_SEND* Send,
    _In_ QUIC_STREAM* Stream,
    _In_ uint32_t SendFlag
    );

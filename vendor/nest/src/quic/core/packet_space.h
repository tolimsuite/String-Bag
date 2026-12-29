typedef enum QUIC_ENCRYPT_LEVEL {

    QUIC_ENCRYPT_LEVEL_INITIAL,
    QUIC_ENCRYPT_LEVEL_HANDSHAKE,
    QUIC_ENCRYPT_LEVEL_1_RTT,

    QUIC_ENCRYPT_LEVEL_COUNT

} QUIC_ENCRYPT_LEVEL;

QUIC_INLINE
QUIC_PACKET_KEY_TYPE
QuicEncryptLevelToKeyType(
    QUIC_ENCRYPT_LEVEL Level
    )
{
    switch (Level) {
    case QUIC_ENCRYPT_LEVEL_INITIAL:    return QUIC_PACKET_KEY_INITIAL;
    case QUIC_ENCRYPT_LEVEL_HANDSHAKE:  return QUIC_PACKET_KEY_HANDSHAKE;
    case QUIC_ENCRYPT_LEVEL_1_RTT:
    default:                            return QUIC_PACKET_KEY_1_RTT;
    }
}

QUIC_INLINE
QUIC_ENCRYPT_LEVEL
QuicKeyTypeToEncryptLevel(
    QUIC_PACKET_KEY_TYPE KeyType
    )
{
    switch (KeyType) {
    case QUIC_PACKET_KEY_INITIAL:      return QUIC_ENCRYPT_LEVEL_INITIAL;
    case QUIC_PACKET_KEY_0_RTT:        return QUIC_ENCRYPT_LEVEL_1_RTT;
    case QUIC_PACKET_KEY_HANDSHAKE:    return QUIC_ENCRYPT_LEVEL_HANDSHAKE;
    case QUIC_PACKET_KEY_1_RTT:
    default:                           return QUIC_ENCRYPT_LEVEL_1_RTT;
    }
}

typedef struct QUIC_PACKET_SPACE {




    QUIC_ENCRYPT_LEVEL EncryptLevel;




    uint8_t DeferredPacketsCount;





    uint64_t NextRecvPacketNumber;




    uint64_t EcnEctCounter;
    uint64_t EcnCeCounter;




    QUIC_CONNECTION* Connection;




    QUIC_RX_PACKET* DeferredPackets;





    QUIC_ACK_TRACKER AckTracker;




    uint64_t WriteKeyPhaseStartPacketNumber;




    uint64_t ReadKeyPhaseStartPacketNumber;




    uint64_t CurrentKeyPhaseBytesSent;




    BOOLEAN CurrentKeyPhase : 1;




    BOOLEAN AwaitingKeyPhaseConfirmation: 1;

} QUIC_PACKET_SPACE;




QUIC_INLINE
QUIC_PACKET_SPACE*
QuicAckTrackerGetPacketSpace(
    _In_ QUIC_ACK_TRACKER* Tracker
    )
{
    return CXPLAT_CONTAINING_RECORD(Tracker, QUIC_PACKET_SPACE, AckTracker);
}




_IRQL_requires_max_(DISPATCH_LEVEL)
QUIC_STATUS
QuicPacketSpaceInitialize(
    _In_ QUIC_CONNECTION* Connection,
    _In_ QUIC_ENCRYPT_LEVEL EncryptLevel,
    _Out_ QUIC_PACKET_SPACE** NewPackets
    );




_IRQL_requires_max_(PASSIVE_LEVEL)
void
QuicPacketSpaceUninitialize(
    _In_ QUIC_PACKET_SPACE* Packets
    );




_IRQL_requires_max_(DISPATCH_LEVEL)
void
QuicPacketSpaceReset(
    _In_ QUIC_PACKET_SPACE* Packets
    );

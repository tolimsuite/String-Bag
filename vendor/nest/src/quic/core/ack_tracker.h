#if defined(__cplusplus)
extern "C" {
#endif

typedef struct QUIC_ACK_TRACKER {






    QUIC_RANGE PacketNumbersReceived;






    QUIC_RANGE PacketNumbersToAck;




    QUIC_ACK_ECN_EX ReceivedECN;




    uint64_t LargestPacketNumberAcknowledged;




    uint64_t LargestPacketNumberRecvTime;




    uint16_t AckElicitingPacketsToAcknowledge;





    BOOLEAN AlreadyWrittenAckFrame : 1;




    BOOLEAN NonZeroRecvECN : 1;

} QUIC_ACK_TRACKER;




_IRQL_requires_max_(DISPATCH_LEVEL)
void
QuicAckTrackerInitialize(
    _Inout_ QUIC_ACK_TRACKER* Tracker
    );




_IRQL_requires_max_(PASSIVE_LEVEL)
void
QuicAckTrackerUninitialize(
    _Inout_ QUIC_ACK_TRACKER* Tracker
    );




_IRQL_requires_max_(DISPATCH_LEVEL)
void
QuicAckTrackerReset(
    _Inout_ QUIC_ACK_TRACKER* Tracker
    );




_IRQL_requires_max_(DISPATCH_LEVEL)
BOOLEAN
QuicAckTrackerAddPacketNumber(
    _Inout_ QUIC_ACK_TRACKER* Tracker,
    _In_ uint64_t PacketNumber
    );

BOOLEAN
QuicAckTrackerDidHitReorderingThreshold(
    _In_ QUIC_ACK_TRACKER* Tracker,
    _In_ uint8_t ReorderingThreshold
    );

typedef enum QUIC_ACK_TYPE {
    QUIC_ACK_TYPE_NON_ACK_ELICITING,
    QUIC_ACK_TYPE_ACK_ELICITING,
    QUIC_ACK_TYPE_ACK_IMMEDIATE,
} QUIC_ACK_TYPE;




_IRQL_requires_max_(DISPATCH_LEVEL)
void
QuicAckTrackerAckPacket(
    _Inout_ QUIC_ACK_TRACKER* Tracker,
    _In_ uint64_t PacketNumber,
    _In_ uint64_t RecvTimeUs,
    _In_ CXPLAT_ECN_TYPE ECN,
    _In_ QUIC_ACK_TYPE AckType
    );





_IRQL_requires_max_(DISPATCH_LEVEL)
BOOLEAN
QuicAckTrackerAckFrameEncode(
    _Inout_ QUIC_ACK_TRACKER* Tracker,
    _Inout_ QUIC_PACKET_BUILDER* Builder
    );




_IRQL_requires_max_(DISPATCH_LEVEL)
void
QuicAckTrackerOnAckFrameAcked(
    _Inout_ QUIC_ACK_TRACKER* Tracker,
    _In_ uint64_t LargestAckedPacketNumber
    );





_IRQL_requires_max_(DISPATCH_LEVEL)
QUIC_INLINE
BOOLEAN
QuicAckTrackerHasPacketsToAck(
    _In_ const QUIC_ACK_TRACKER* Tracker
    )
{
    return
        !Tracker->AlreadyWrittenAckFrame &&
        QuicRangeSize(&Tracker->PacketNumbersToAck) != 0;
}

#if defined(__cplusplus)
}
#endif




typedef struct QUIC_PACKET_BUILDER {




    QUIC_CONNECTION* Connection;




    QUIC_PATH* Path;




    QUIC_CID_HASH_ENTRY* SourceCid;




    CXPLAT_SEND_DATA* SendData;





    QUIC_BUFFER* Datagram;




    QUIC_PACKET_KEY* Key;




    uint8_t CipherBatch[CXPLAT_HP_SAMPLE_LENGTH * QUIC_MAX_CRYPTO_BATCH_COUNT];




    uint8_t HpMask[CXPLAT_HP_SAMPLE_LENGTH * QUIC_MAX_CRYPTO_BATCH_COUNT];





    uint8_t* HeaderBatch[QUIC_MAX_CRYPTO_BATCH_COUNT];




    uint8_t PacketBatchSent : 1;





    uint8_t PacketBatchRetransmittable : 1;




    uint8_t BatchCount : 4;




    uint8_t EcnEctSet : 1;




    uint8_t WrittenConnectionCloseFrame : 1;




    uint8_t InitialKeysDiscarded : 1;




    uint8_t TotalCountDatagrams;





    uint8_t EncryptionOverhead;




    QUIC_ENCRYPT_LEVEL EncryptLevel;




    uint8_t PacketType;




    uint8_t PacketNumberLength;




    uint16_t DatagramLength;




    uint32_t TotalDatagramsLength;





    uint16_t MinimumDatagramLength;




    uint16_t PacketStart;




    uint16_t HeaderLength;





    uint16_t PayloadLengthOffset;




    uint32_t SendAllowance;

    uint64_t BatchId;




    QUIC_SENT_PACKET_METADATA* Metadata;
    QUIC_MAX_SENT_PACKET_METADATA MetadataStorage;

} QUIC_PACKET_BUILDER;

CXPLAT_STATIC_ASSERT(
    sizeof(QUIC_PACKET_BUILDER) < 1024,
    "Packet builder should be small enough to fit on the stack.");




_IRQL_requires_max_(DISPATCH_LEVEL)
_Success_(return != FALSE)
BOOLEAN
QuicPacketBuilderInitialize(
    _Inout_ QUIC_PACKET_BUILDER* Builder,
    _In_ QUIC_CONNECTION* Connection,
    _In_ QUIC_PATH* Path
    );




_IRQL_requires_max_(PASSIVE_LEVEL)
void
QuicPacketBuilderCleanup(
    _Inout_ QUIC_PACKET_BUILDER* Builder
    );




_IRQL_requires_max_(PASSIVE_LEVEL)
_Success_(return != FALSE)
BOOLEAN
QuicPacketBuilderPrepareForControlFrames(
    _Inout_ QUIC_PACKET_BUILDER* Builder,
    _In_ BOOLEAN IsTailLossProbe,
    _In_ uint32_t SendFlags
    );




_IRQL_requires_max_(PASSIVE_LEVEL)
_Success_(return != FALSE)
BOOLEAN
QuicPacketBuilderPrepareForPathMtuDiscovery(
    _Inout_ QUIC_PACKET_BUILDER* Builder
    );




_IRQL_requires_max_(PASSIVE_LEVEL)
_Success_(return != FALSE)
BOOLEAN
QuicPacketBuilderPrepareForStreamFrames(
    _Inout_ QUIC_PACKET_BUILDER* Builder,
    _In_ BOOLEAN IsTailLossProbe
    );




_IRQL_requires_max_(PASSIVE_LEVEL)
BOOLEAN
QuicPacketBuilderFinalize(
    _Inout_ QUIC_PACKET_BUILDER* Builder,
    _In_ BOOLEAN FlushBatchedDatagrams
    );




_IRQL_requires_max_(DISPATCH_LEVEL)
QUIC_INLINE
BOOLEAN
QuicPacketBuilderHasAllowance(
    _In_ const QUIC_PACKET_BUILDER* Builder
    )
{
    return
        Builder->SendAllowance > 0 ||
        QuicCongestionControlGetExemptions(&Builder->Connection->CongestionControl) > 0;
}




_IRQL_requires_max_(DISPATCH_LEVEL)
QUIC_INLINE
BOOLEAN
QuicPacketBuilderAddFrame(
    _Inout_ QUIC_PACKET_BUILDER* Builder,
    _In_ uint8_t FrameType,
    _In_ BOOLEAN IsAckEliciting
    )
{
    CXPLAT_DBG_ASSERT(Builder->Metadata->FrameCount < QUIC_MAX_FRAMES_PER_PACKET);
    Builder->Metadata->Frames[Builder->Metadata->FrameCount].Type = FrameType;
    Builder->Metadata->Flags.IsAckEliciting |= IsAckEliciting;
    return ++Builder->Metadata->FrameCount == QUIC_MAX_FRAMES_PER_PACKET;
}




_IRQL_requires_max_(DISPATCH_LEVEL)
QUIC_INLINE
BOOLEAN
QuicPacketBuilderAddStreamFrame(
    _Inout_ QUIC_PACKET_BUILDER* Builder,
    _In_ QUIC_STREAM* Stream,
    _In_ uint8_t FrameType
    )
{
    Builder->Metadata->Frames[Builder->Metadata->FrameCount].MAX_STREAM_DATA.Stream = Stream;
    QuicStreamSentMetadataIncrement(Stream);
    return QuicPacketBuilderAddFrame(Builder, FrameType, TRUE);
}

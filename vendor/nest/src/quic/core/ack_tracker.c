#include "precomp.h"
#ifdef QUIC_CLOG
#include "ack_tracker.c.clog.h"
#endif

_IRQL_requires_max_(DISPATCH_LEVEL)
void
QuicAckTrackerInitialize(
    _Inout_ QUIC_ACK_TRACKER* Tracker
    )
{

    QuicRangeInitialize(
        QUIC_MAX_RANGE_DUPLICATE_PACKETS,
        QUIC_RANGE_MODE_ARRAY,
        &Tracker->PacketNumbersReceived);


    QuicRangeInitialize(
        QUIC_MAX_RANGE_ACK_PACKETS,
        QUIC_RANGE_MODE_ARRAY,
        &Tracker->PacketNumbersToAck);
}

_IRQL_requires_max_(PASSIVE_LEVEL)
void
QuicAckTrackerUninitialize(
    _Inout_ QUIC_ACK_TRACKER* Tracker
    )
{
    QuicRangeUninitialize(&Tracker->PacketNumbersToAck);
    QuicRangeUninitialize(&Tracker->PacketNumbersReceived);
}

_IRQL_requires_max_(DISPATCH_LEVEL)
void
QuicAckTrackerReset(
    _Inout_ QUIC_ACK_TRACKER* Tracker
    )
{
    Tracker->AckElicitingPacketsToAcknowledge = 0;
    Tracker->LargestPacketNumberAcknowledged = 0;
    Tracker->LargestPacketNumberRecvTime = 0;
    Tracker->AlreadyWrittenAckFrame = FALSE;
    Tracker->NonZeroRecvECN = FALSE;
    CxPlatZeroMemory(&Tracker->ReceivedECN, sizeof(Tracker->ReceivedECN));
    QuicRangeReset(&Tracker->PacketNumbersToAck);
    QuicRangeReset(&Tracker->PacketNumbersReceived);
}

_IRQL_requires_max_(DISPATCH_LEVEL)
BOOLEAN
QuicAckTrackerAddPacketNumber(
    _Inout_ QUIC_ACK_TRACKER* Tracker,
    _In_ uint64_t PacketNumber
    )
{
    BOOLEAN RangeUpdated;
    return
        QuicRangeAddRange(&Tracker->PacketNumbersReceived, PacketNumber, 1, &RangeUpdated) == NULL ||
        !RangeUpdated;
}





BOOLEAN
QuicAckTrackerDidHitReorderingThreshold(
    _In_ QUIC_ACK_TRACKER* Tracker,
    _In_ uint8_t ReorderingThreshold
    )
{
    if (ReorderingThreshold == 0 || QuicRangeSize(&Tracker->PacketNumbersToAck) < 2) {
        return FALSE;
    }

    const uint64_t LargestUnacked = QuicRangeGetMax(&Tracker->PacketNumbersToAck);
    const uint64_t SmallestTracked = QuicRangeGet(&Tracker->PacketNumbersToAck, 0)->Low;









    const uint64_t LargestReported =
        (Tracker->LargestPacketNumberAcknowledged >= SmallestTracked + ReorderingThreshold) ?
            Tracker->LargestPacketNumberAcknowledged - ReorderingThreshold + 1 :
            SmallestTracked;









    for (uint32_t Index = QuicRangeSize(&Tracker->PacketNumbersToAck) - 1; Index > 0; --Index) {
        const uint64_t RangeStart = QuicRangeGet(&Tracker->PacketNumbersToAck, Index)->Low;

        if (LargestReported >= RangeStart) {




            return FALSE;
        }






        uint64_t PreviousSmallestMissing = QuicRangeGetHigh(QuicRangeGet(&Tracker->PacketNumbersToAck, Index - 1)) + 1;
        if (LargestReported > PreviousSmallestMissing) {
            PreviousSmallestMissing = LargestReported;
        }

        if (LargestUnacked - PreviousSmallestMissing >= ReorderingThreshold) {
            return TRUE;
        }
    }

    return FALSE;
}

_IRQL_requires_max_(DISPATCH_LEVEL)
void
QuicAckTrackerAckPacket(
    _Inout_ QUIC_ACK_TRACKER* Tracker,
    _In_ uint64_t PacketNumber,
    _In_ uint64_t RecvTimeUs,
    _In_ CXPLAT_ECN_TYPE ECN,
    _In_ QUIC_ACK_TYPE AckType
    )
{
    QUIC_CONNECTION* Connection = QuicAckTrackerGetPacketSpace(Tracker)->Connection;
    _Analysis_assume_(Connection != NULL);






    CXPLAT_DBG_ASSERT(PacketNumber <= QUIC_VAR_INT_MAX);

    uint64_t CurLargestPacketNumber;
    if (QuicRangeGetMaxSafe(&Tracker->PacketNumbersToAck, &CurLargestPacketNumber) &&
        CurLargestPacketNumber > PacketNumber) {




        Connection->Stats.Recv.ReorderedPackets++;
    }

    if (!QuicRangeAddValue(&Tracker->PacketNumbersToAck, PacketNumber)) {



        QuicConnTransportError(Connection, QUIC_ERROR_INTERNAL_ERROR);
        return;
    }

    QuicTraceLogVerbose(
        PacketRxMarkedForAck,
        "[%c][RX][%llu] Marked for ACK (ECN=%hhu)",
        PtkConnPre(Connection),
        PacketNumber,
        (uint8_t)ECN);

    BOOLEAN NewLargestPacketNumber =
        PacketNumber == QuicRangeGetMax(&Tracker->PacketNumbersToAck);
    if (NewLargestPacketNumber) {
        Tracker->LargestPacketNumberRecvTime = RecvTimeUs;
    }

    switch (ECN) {
        case CXPLAT_ECN_ECT_1:
            Tracker->NonZeroRecvECN = TRUE;
            Tracker->ReceivedECN.ECT_1_Count++;
            break;
        case CXPLAT_ECN_ECT_0:
            Tracker->NonZeroRecvECN = TRUE;
            Tracker->ReceivedECN.ECT_0_Count++;
            break;
        case CXPLAT_ECN_CE:
            Tracker->NonZeroRecvECN = TRUE;
            Tracker->ReceivedECN.CE_Count++;
            break;
        default:
            break;
    }

    Tracker->AlreadyWrittenAckFrame = FALSE;

    if (AckType == QUIC_ACK_TYPE_NON_ACK_ELICITING) {
        goto Exit;
    }

    Tracker->AckElicitingPacketsToAcknowledge++;

    if (Connection->Send.SendFlags & QUIC_CONN_SEND_FLAG_ACK) {
        goto Exit;
    }

















    if (AckType == QUIC_ACK_TYPE_ACK_IMMEDIATE ||
        Connection->Settings.MaxAckDelayMs == 0 ||
        (Tracker->AckElicitingPacketsToAcknowledge >= (uint16_t)Connection->PacketTolerance) ||
        (NewLargestPacketNumber &&
        QuicAckTrackerDidHitReorderingThreshold(Tracker, Connection->ReorderingThreshold))) {



        QuicSendSetSendFlag(&Connection->Send, QUIC_CONN_SEND_FLAG_ACK);

    } else if (Tracker->AckElicitingPacketsToAcknowledge == 1) {





        QuicSendStartDelayedAckTimer(&Connection->Send);
    }

Exit:

    QuicSendValidate(&Connection->Send);
}

_IRQL_requires_max_(DISPATCH_LEVEL)
BOOLEAN
QuicAckTrackerAckFrameEncode(
    _Inout_ QUIC_ACK_TRACKER* Tracker,
    _Inout_ QUIC_PACKET_BUILDER* Builder
    )
{
    CXPLAT_DBG_ASSERT(QuicAckTrackerHasPacketsToAck(Tracker));

    const uint64_t Timestamp = CxPlatTimeUs64();
    const uint64_t AckDelay =
        CxPlatTimeDiff64(Tracker->LargestPacketNumberRecvTime, Timestamp)
          >> Builder->Connection->AckDelayExponent;




    uint16_t Offset = Builder->DatagramLength;

    if (Builder->Connection->State.TimestampSendNegotiated &&
        Builder->EncryptLevel == QUIC_ENCRYPT_LEVEL_1_RTT) {
        QUIC_TIMESTAMP_EX Frame = { Timestamp - Builder->Connection->Stats.Timing.Start };
        if (!QuicTimestampFrameEncode(
                &Frame,
                &Offset,
                (uint16_t)Builder->Datagram->Length - Builder->EncryptionOverhead,
                Builder->Datagram->Buffer)) {
            return FALSE;
        }
    }

    if (!QuicAckFrameEncode(
            &Tracker->PacketNumbersToAck,
            AckDelay,
            Tracker->NonZeroRecvECN ?
                &Tracker->ReceivedECN :
                NULL,
            &Offset,
            (uint16_t)Builder->Datagram->Length - Builder->EncryptionOverhead,
            Builder->Datagram->Buffer)) {
        return FALSE;
    }

    Builder->DatagramLength = Offset;

    if (Tracker->AckElicitingPacketsToAcknowledge) {
        Tracker->AckElicitingPacketsToAcknowledge = 0;
        QuicSendUpdateAckState(&Builder->Connection->Send);
    }

    Tracker->AlreadyWrittenAckFrame = TRUE;
    Tracker->LargestPacketNumberAcknowledged =
        Builder->Metadata->Frames[Builder->Metadata->FrameCount].ACK.LargestAckedPacketNumber =
        QuicRangeGetMax(&Tracker->PacketNumbersToAck);
    (void)QuicPacketBuilderAddFrame(Builder, QUIC_FRAME_ACK, FALSE);

    return TRUE;
}

_IRQL_requires_max_(DISPATCH_LEVEL)
void
QuicAckTrackerOnAckFrameAcked(
    _Inout_ QUIC_ACK_TRACKER* Tracker,
    _In_ uint64_t LargestAckedPacketNumber
    )
{
    QUIC_CONNECTION* Connection = QuicAckTrackerGetPacketSpace(Tracker)->Connection;





    QuicRangeSetMin(
        &Tracker->PacketNumbersToAck,
        LargestAckedPacketNumber + 1);

    if (!QuicAckTrackerHasPacketsToAck(Tracker) &&
        Tracker->AckElicitingPacketsToAcknowledge) {







        Tracker->AckElicitingPacketsToAcknowledge = 0;
        QuicSendUpdateAckState(&Connection->Send);
    }
}

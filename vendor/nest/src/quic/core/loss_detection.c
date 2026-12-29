#include "precomp.h"
#ifdef QUIC_CLOG
#include "loss_detection.c.clog.h"
#endif

_IRQL_requires_max_(PASSIVE_LEVEL)
BOOLEAN
QuicLossDetectionRetransmitFrames(
    _In_ QUIC_LOSS_DETECTION* LossDetection,
    _In_ QUIC_SENT_PACKET_METADATA* Packet,
    _In_ BOOLEAN ReleasePacket
    );

_IRQL_requires_max_(PASSIVE_LEVEL)
void
QuicLossDetectionOnPacketDiscarded(
    _In_ QUIC_LOSS_DETECTION* LossDetection,
    _In_ QUIC_SENT_PACKET_METADATA* Packet,
    _In_ BOOLEAN DiscardedForLoss
    );

_IRQL_requires_max_(PASSIVE_LEVEL)
void
QuicLossDetectionInitializeInternalState(
    _In_ QUIC_LOSS_DETECTION* LossDetection
    )
{
    LossDetection->PacketsInFlight = 0;
    LossDetection->TimeOfLastPacketSent = 0;
    LossDetection->TotalBytesSent = 0;
    LossDetection->TotalBytesAcked = 0;
    LossDetection->TotalBytesSentAtLastAck = 0;
    LossDetection->TimeOfLastPacketAcked = 0;
    LossDetection->TimeOfLastAckedPacketSent = 0;
    LossDetection->AdjustedLastAckedTime = 0;
    LossDetection->ProbeCount = 0;
}

#if DEBUG
_IRQL_requires_max_(PASSIVE_LEVEL)
void
QuicLossValidate(
    _In_ QUIC_LOSS_DETECTION* LossDetection
    )
{
    uint32_t AckElicitingPackets = 0;
    QUIC_SENT_PACKET_METADATA** Tail = &LossDetection->SentPackets;
    while (*Tail) {
        CXPLAT_DBG_ASSERT(!(*Tail)->Flags.Freed);
        if ((*Tail)->Flags.IsAckEliciting) {
            AckElicitingPackets++;
        }
        Tail = &((*Tail)->Next);
    }
    CXPLAT_DBG_ASSERT(Tail == LossDetection->SentPacketsTail);
    CXPLAT_DBG_ASSERT(LossDetection->PacketsInFlight == AckElicitingPackets);

    Tail = &LossDetection->LostPackets;
    while (*Tail) {
        CXPLAT_DBG_ASSERT(!(*Tail)->Flags.Freed);
        Tail = &((*Tail)->Next);
    }
    CXPLAT_DBG_ASSERT(Tail == LossDetection->LostPacketsTail);
}
#else
#define QuicLossValidate(LossDetection)
#endif

_IRQL_requires_max_(PASSIVE_LEVEL)
void
QuicLossDetectionInitialize(
    _Inout_ QUIC_LOSS_DETECTION* LossDetection
    )
{
    LossDetection->SentPackets = NULL;
    LossDetection->SentPacketsTail = &LossDetection->SentPackets;
    LossDetection->LostPackets = NULL;
    LossDetection->LostPacketsTail = &LossDetection->LostPackets;
    QuicLossDetectionInitializeInternalState(LossDetection);
}

_IRQL_requires_max_(PASSIVE_LEVEL)
void
QuicLossDetectionUninitialize(
    _In_ QUIC_LOSS_DETECTION* LossDetection
    )
{
    QUIC_CONNECTION* Connection = QuicLossDetectionGetConnection(LossDetection);

    while (LossDetection->SentPackets != NULL) {
        QUIC_SENT_PACKET_METADATA* Packet = LossDetection->SentPackets;
        LossDetection->SentPackets = LossDetection->SentPackets->Next;

        if (Packet->Flags.IsAckEliciting) {
            QuicTraceLogVerbose(
                PacketTxDiscarded,
                "[%c][TX][%llu] Thrown away on shutdown",
                PtkConnPre(Connection),
                Packet->PacketNumber);

        }

        QuicLossDetectionOnPacketDiscarded(LossDetection, Packet, FALSE);
    }
    while (LossDetection->LostPackets != NULL) {
        QUIC_SENT_PACKET_METADATA* Packet = LossDetection->LostPackets;
        LossDetection->LostPackets = LossDetection->LostPackets->Next;

        QuicTraceLogVerbose(
            PacketTxLostDiscarded,
            "[%c][TX][%llu] Thrown away on shutdown (lost packet)",
            PtkConnPre(Connection),
            Packet->PacketNumber);

        QuicLossDetectionOnPacketDiscarded(LossDetection, Packet, FALSE);
    }
}

_IRQL_requires_max_(PASSIVE_LEVEL)
void
QuicLossDetectionReset(
    _In_ QUIC_LOSS_DETECTION* LossDetection
    )
{
    QUIC_CONNECTION* Connection = QuicLossDetectionGetConnection(LossDetection);

    QuicConnTimerCancel(Connection, QUIC_CONN_TIMER_LOSS_DETECTION);




    QuicLossDetectionInitializeInternalState(LossDetection);





    while (LossDetection->SentPackets != NULL) {
        QUIC_SENT_PACKET_METADATA* Packet = LossDetection->SentPackets;
        LossDetection->SentPackets = LossDetection->SentPackets->Next;
        QuicLossDetectionRetransmitFrames(LossDetection, Packet, TRUE);
    }
    LossDetection->SentPacketsTail = &LossDetection->SentPackets;

    while (LossDetection->LostPackets != NULL) {
        QUIC_SENT_PACKET_METADATA* Packet = LossDetection->LostPackets;
        LossDetection->LostPackets = LossDetection->LostPackets->Next;
        QuicLossDetectionRetransmitFrames(LossDetection, Packet, TRUE);
    }
    LossDetection->LostPacketsTail = &LossDetection->LostPackets;

    QuicLossValidate(LossDetection);
}






_IRQL_requires_max_(PASSIVE_LEVEL)
QUIC_SENT_PACKET_METADATA*
QuicLossDetectionOldestOutstandingPacket(
    _In_ QUIC_LOSS_DETECTION* LossDetection
    )
{
    QUIC_SENT_PACKET_METADATA* Packet = LossDetection->SentPackets;
    while (Packet != NULL && !Packet->Flags.IsAckEliciting) {
        Packet = Packet->Next;
    }
    return Packet;
}

_IRQL_requires_max_(PASSIVE_LEVEL)
uint64_t
QuicLossDetectionComputeProbeTimeout(
    _In_ QUIC_LOSS_DETECTION* LossDetection,
    _In_ const QUIC_PATH* Path,
    _In_ uint32_t Count
    )
{
    QUIC_CONNECTION* Connection = QuicLossDetectionGetConnection(LossDetection);

    CXPLAT_DBG_ASSERT(Path->SmoothedRtt != 0);




    uint64_t Pto =
        Path->SmoothedRtt +
        4 * Path->RttVariance +
        MS_TO_US(Connection->PeerTransportParams.MaxAckDelay);
    Pto *= Count;
    return Pto;
}

typedef enum QUIC_LOSS_TIMER_TYPE {
    LOSS_TIMER_INITIAL,
    LOSS_TIMER_RACK,
    LOSS_TIMER_PROBE
} QUIC_LOSS_TIMER_TYPE;

_IRQL_requires_max_(PASSIVE_LEVEL)
void
QuicLossDetectionUpdateTimer(
    _In_ QUIC_LOSS_DETECTION* LossDetection,
    _In_ BOOLEAN ExecuteImmediatelyIfNecessary
    )
{
    QUIC_CONNECTION* Connection = QuicLossDetectionGetConnection(LossDetection);

    if (Connection->State.ClosedLocally || Connection->State.ClosedRemotely) {



        QuicConnTimerCancel(Connection, QUIC_CONN_TIMER_LOSS_DETECTION);
        return;
    }

    const QUIC_SENT_PACKET_METADATA* OldestPacket =
        QuicLossDetectionOldestOutstandingPacket(LossDetection);

    if (OldestPacket == NULL &&
        (QuicConnIsServer(Connection) ||
         Connection->Crypto.TlsState.WriteKey == QUIC_PACKET_KEY_1_RTT)) {






        QuicConnTimerCancel(Connection, QUIC_CONN_TIMER_LOSS_DETECTION);
        return;
    }

    QUIC_PATH* Path = QuicPathGetActive(&Connection->Paths);

    if (!Path->IsPeerValidated && Path->Allowance < QUIC_MIN_SEND_ALLOWANCE) {




        QuicConnTimerCancel(Connection, QUIC_CONN_TIMER_LOSS_DETECTION);
        return;
    }

    uint64_t TimeNow = CxPlatTimeUs64();

    CXPLAT_DBG_ASSERT(Path->SmoothedRtt != 0);

    uint64_t TimeFires;
    QUIC_LOSS_TIMER_TYPE TimeoutType;
    if (OldestPacket != NULL &&
        OldestPacket->PacketNumber < LossDetection->LargestAck &&
        QuicKeyTypeToEncryptLevel(OldestPacket->Flags.KeyType) <= LossDetection->LargestAckEncryptLevel) {






        TimeoutType = LOSS_TIMER_RACK;
        uint64_t RttUs = CXPLAT_MAX(Path->SmoothedRtt, Path->LatestRttSample);
        TimeFires = OldestPacket->SentTime + QUIC_TIME_REORDER_THRESHOLD(RttUs);

    } else if (!Path->GotFirstRttSample) {




        TimeoutType = LOSS_TIMER_INITIAL;
        TimeFires =
            LossDetection->TimeOfLastPacketSent +
            ((Path->SmoothedRtt + 4 * Path->RttVariance) << LossDetection->ProbeCount);

    } else {
        TimeoutType = LOSS_TIMER_PROBE;
        TimeFires =
            LossDetection->TimeOfLastPacketSent +
            QuicLossDetectionComputeProbeTimeout(
                LossDetection, Path, 1 << LossDetection->ProbeCount);
    }

    uint64_t Delay;
    if (CxPlatTimeAtOrBefore64(TimeFires, TimeNow)) {



        Delay = 0;

    } else {
        Delay = CxPlatTimeDiff64(TimeNow, TimeFires);

        if (OldestPacket != NULL) {




            const uint64_t DisconnectTime =
                OldestPacket->SentTime + MS_TO_US(Connection->Settings.DisconnectTimeoutMs);
            if (CxPlatTimeAtOrBefore64(DisconnectTime, TimeNow)) {
                Delay = 0;
            } else {
                const uint64_t MaxDelay = CxPlatTimeDiff64(TimeNow, DisconnectTime);
                if (Delay > MaxDelay) {
                    Delay = MaxDelay;
                }
            }
        }
    }

    if (Delay == 0 && ExecuteImmediatelyIfNecessary) {





        QuicLossDetectionProcessTimerOperation(LossDetection);

    } else {
        QuicTraceEvent(
            ConnLossDetectionTimerSet,
            "[conn][%p] Setting loss detection %hhu timer for %u us. (ProbeCount=%hu)",
            Connection,
            TimeoutType,
            (uint32_t)Delay,
            LossDetection->ProbeCount);
        UNREFERENCED_PARAMETER(TimeoutType);
        QuicConnTimerSetEx(Connection, QUIC_CONN_TIMER_LOSS_DETECTION, Delay, TimeNow);
    }
}

_IRQL_requires_max_(PASSIVE_LEVEL)
void
QuicLossDetectionOnPacketSent(
    _In_ QUIC_LOSS_DETECTION* LossDetection,
    _In_ QUIC_PATH* Path,
    _In_ QUIC_SENT_PACKET_METADATA* TempSentPacket
    )
{
    QUIC_CONNECTION* Connection = QuicLossDetectionGetConnection(LossDetection);
    CXPLAT_DBG_ASSERT(TempSentPacket->FrameCount != 0);




    QUIC_SENT_PACKET_METADATA* SentPacket =
        QuicSentPacketPoolGetPacketMetadata(
            &Connection->Partition->SentPacketPool,
            TempSentPacket->FrameCount);
    if (SentPacket == NULL) {




        QuicTraceEvent(
            AllocFailure,
            "Allocation of '%s' failed. (%llu bytes)",
            "Sent packet metadata",
            SIZEOF_QUIC_SENT_PACKET_METADATA(TempSentPacket->FrameCount));
        QuicLossDetectionRetransmitFrames(LossDetection, TempSentPacket, FALSE);
        QuicSentPacketMetadataReleaseFrames(TempSentPacket, Connection);
        return;
    }

    CxPlatCopyMemory(
        SentPacket,
        TempSentPacket,
        sizeof(QUIC_SENT_PACKET_METADATA) +
        sizeof(QUIC_SENT_FRAME_METADATA) * TempSentPacket->FrameCount);

    LossDetection->LargestSentPacketNumber = TempSentPacket->PacketNumber;




    SentPacket->Next = NULL;
    *LossDetection->SentPacketsTail = SentPacket;
    LossDetection->SentPacketsTail = &SentPacket->Next;

    CXPLAT_DBG_ASSERT(
        SentPacket->Flags.KeyType != QUIC_PACKET_KEY_0_RTT ||
        SentPacket->Flags.IsAckEliciting);

    Connection->Stats.Send.TotalPackets++;
    Connection->Stats.Send.TotalBytes += TempSentPacket->PacketLength;
    if (SentPacket->Flags.IsAckEliciting) {

        if (LossDetection->PacketsInFlight == 0) {
            QuicConnResetIdleTimeout(Connection);
        }

        Connection->Stats.Send.RetransmittablePackets++;
        LossDetection->PacketsInFlight++;
        LossDetection->TimeOfLastPacketSent = SentPacket->SentTime;

        if (!Path->IsPeerValidated) {
            QuicPathDecrementAllowance(
                Connection, Path, SentPacket->PacketLength);
        }

        QuicCongestionControlOnDataSent(
            &Connection->CongestionControl, SentPacket->PacketLength);
    }

    uint64_t SendPostedBytes = Connection->SendBuffer.PostedBytes;

    CXPLAT_LIST_ENTRY* Entry = Connection->Send.SendStreams.Flink;
    QUIC_STREAM* Stream =
        (Entry != &(Connection->Send.SendStreams)) ?
          CXPLAT_CONTAINING_RECORD(Entry, QUIC_STREAM, SendLink) :
          NULL;

    if (SendPostedBytes < Path->Mtu &&
        QuicCongestionControlCanSend(&Connection->CongestionControl) &&
        !QuicCryptoHasPendingCryptoFrame(&Connection->Crypto) &&
        (Stream && QuicStreamAllowedByPeer(Stream)) && !QuicStreamCanSendNow(Stream, FALSE)) {
        QuicCongestionControlSetAppLimited(&Connection->CongestionControl);
    }

    SentPacket->Flags.IsAppLimited = QuicCongestionControlIsAppLimited(&Connection->CongestionControl);

    LossDetection->TotalBytesSent += TempSentPacket->PacketLength;

    SentPacket->TotalBytesSent = LossDetection->TotalBytesSent;

    SentPacket->Flags.HasLastAckedPacketInfo = FALSE;
    if (LossDetection->TimeOfLastPacketAcked) {
        SentPacket->Flags.HasLastAckedPacketInfo = TRUE;

        SentPacket->LastAckedPacketInfo.SentTime = LossDetection->TimeOfLastAckedPacketSent;
        SentPacket->LastAckedPacketInfo.AckTime = LossDetection->TimeOfLastPacketAcked;
        SentPacket->LastAckedPacketInfo.AdjustedAckTime = LossDetection->AdjustedLastAckedTime;
        SentPacket->LastAckedPacketInfo.TotalBytesSent = LossDetection->TotalBytesSentAtLastAck;
        SentPacket->LastAckedPacketInfo.TotalBytesAcked = LossDetection->TotalBytesAcked;
    }

    QuicLossValidate(LossDetection);
}

_IRQL_requires_max_(PASSIVE_LEVEL)
void
QuicLossDetectionOnPacketAcknowledged(
    _In_ QUIC_LOSS_DETECTION* LossDetection,
    _In_ QUIC_ENCRYPT_LEVEL EncryptLevel,
    _In_ QUIC_SENT_PACKET_METADATA* Packet,
    _In_ BOOLEAN IsImplicit,
    _In_ uint64_t AckTime,
    _In_ uint64_t AckDelay
    )
{
    QUIC_CONNECTION* Connection = QuicLossDetectionGetConnection(LossDetection);
    QUIC_PATH* Path = QuicConnGetPathByID(Connection, Packet->PathId);

    _Analysis_assume_(
        EncryptLevel >= QUIC_ENCRYPT_LEVEL_INITIAL &&
        EncryptLevel < QUIC_ENCRYPT_LEVEL_COUNT);

    if (QuicConnIsClient(Connection) &&
        !Connection->State.HandshakeConfirmed &&
        Packet->Flags.KeyType == QUIC_PACKET_KEY_1_RTT) {
        QuicTraceLogConnInfo(
            HandshakeConfirmedAck,
            Connection,
            "Handshake confirmed (ack)");
        QuicCryptoHandshakeConfirmed(&Connection->Crypto, TRUE);
    }

    QUIC_PACKET_SPACE* PacketSpace = Connection->Packets[QUIC_ENCRYPT_LEVEL_1_RTT];
    if (EncryptLevel == QUIC_ENCRYPT_LEVEL_1_RTT &&
        PacketSpace->AwaitingKeyPhaseConfirmation &&
        Packet->Flags.KeyPhase == PacketSpace->CurrentKeyPhase &&
        Packet->PacketNumber >= PacketSpace->WriteKeyPhaseStartPacketNumber) {
        QuicTraceLogConnVerbose(
            KeyChangeConfirmed,
            Connection,
            "Key change confirmed by peer");
        PacketSpace->AwaitingKeyPhaseConfirmation = FALSE;
    }

    for (uint8_t i = 0; i < Packet->FrameCount; i++) {
        switch (Packet->Frames[i].Type) {

        case QUIC_FRAME_ACK:
        case QUIC_FRAME_ACK_1:
            QuicAckTrackerOnAckFrameAcked(
                &Connection->Packets[EncryptLevel]->AckTracker,
                Packet->Frames[i].ACK.LargestAckedPacketNumber);
            break;

        case QUIC_FRAME_RESET_STREAM:
            QuicStreamOnResetAck(Packet->Frames[i].RESET_STREAM.Stream);
            break;

        case QUIC_FRAME_RELIABLE_RESET_STREAM:
            QuicStreamOnResetReliableAck(Packet->Frames[i].RELIABLE_RESET_STREAM.Stream);
            break;

        case QUIC_FRAME_CRYPTO:
            QuicCryptoOnAck(&Connection->Crypto, &Packet->Frames[i]);
            break;

        case QUIC_FRAME_STREAM:
        case QUIC_FRAME_STREAM_1:
        case QUIC_FRAME_STREAM_2:
        case QUIC_FRAME_STREAM_3:
        case QUIC_FRAME_STREAM_4:
        case QUIC_FRAME_STREAM_5:
        case QUIC_FRAME_STREAM_6:
        case QUIC_FRAME_STREAM_7:
            QuicStreamOnAck(
                Packet->Frames[i].STREAM.Stream,
                Packet->Flags,
                &Packet->Frames[i]);
            break;

        case QUIC_FRAME_STREAM_DATA_BLOCKED:
            if (Packet->Frames[i].STREAM_DATA_BLOCKED.Stream->OutFlowBlockedReasons &
                QUIC_FLOW_BLOCKED_STREAM_FLOW_CONTROL) {







                QuicSendSetStreamSendFlag(
                    &Connection->Send,
                    Packet->Frames[i].STREAM_DATA_BLOCKED.Stream,
                    QUIC_STREAM_SEND_FLAG_DATA_BLOCKED,
                    FALSE);
            }
            break;

        case QUIC_FRAME_NEW_CONNECTION_ID: {
            BOOLEAN IsLastCid;
            QUIC_CID_HASH_ENTRY* SourceCid =
                QuicConnGetSourceCidFromSeq(
                    Connection,
                    Packet->Frames[i].NEW_CONNECTION_ID.Sequence,
                    FALSE,
                    &IsLastCid);
            if (SourceCid != NULL) {
                SourceCid->CID.Acknowledged = TRUE;
            }
            break;
        }

        case QUIC_FRAME_RETIRE_CONNECTION_ID: {
            QUIC_CID_LIST_ENTRY* DestCid =
                QuicConnGetRetiredDestCidFromSeq(
                    Connection,
                    Packet->Frames[i].RETIRE_CONNECTION_ID.Sequence,
                    TRUE);
            if (DestCid != NULL) {
                CXPLAT_DBG_ASSERT(DestCid->CID.Retired);
                QuicCidValidateUnused(&Connection->Paths, DestCid);
                CXPLAT_DBG_ASSERT(Connection->DestCidsPendingDeletionCount > 0);
                Connection->DestCidsPendingDeletionCount--;
                CXPLAT_FREE(DestCid, QUIC_POOL_CIDLIST);
            }
            break;
        }

        case QUIC_FRAME_DATAGRAM:
        case QUIC_FRAME_DATAGRAM_1:
            QuicDatagramIndicateSendStateChange(
                Connection,
                &Packet->Frames[i].DATAGRAM.ClientContext,
                Packet->Flags.SuspectedLost ?
                    QUIC_DATAGRAM_SEND_ACKNOWLEDGED_SPURIOUS :
                    QUIC_DATAGRAM_SEND_ACKNOWLEDGED);
            Packet->Frames[i].DATAGRAM.ClientContext = NULL;
            break;

        case QUIC_FRAME_HANDSHAKE_DONE:
            QuicCryptoHandshakeConfirmed(&Connection->Crypto, TRUE);
            break;
        }
    }

    if (Path != NULL) {
        uint16_t PacketMtu =
            PacketSizeFromUdpPayloadSize(
                QuicAddrGetFamily(&Path->Route.RemoteAddress),
                Packet->PacketLength);
        BOOLEAN ChangedMtu = FALSE;
        if (!Path->IsMinMtuValidated &&
            PacketMtu >= Path->Mtu) {
            Path->IsMinMtuValidated = TRUE;
            ChangedMtu = PacketMtu > Path->Mtu;
            QuicTraceLogConnInfo(
                PathMinMtuValidated,
                Connection,
                "Path[%u] Minimum MTU validated",
                Path->ID);
        }

        if (Packet->Flags.IsMtuProbe) {
            CXPLAT_DBG_ASSERT(Path->IsMinMtuValidated);
            if (QuicMtuDiscoveryOnAckedPacket(
                    &Path->MtuDiscovery,
                    PacketMtu,
                    Connection)) {
                ChangedMtu = TRUE;
            }
        }
        if (ChangedMtu) {
            QuicDatagramOnSendStateChanged(&Connection->Datagram);
        }
    }

    if (!IsImplicit) {
        LossDetection->TotalBytesAcked += Packet->PacketLength;
        LossDetection->TotalBytesSentAtLastAck = Packet->TotalBytesSent;
        LossDetection->TimeOfLastPacketAcked = AckTime;
        LossDetection->TimeOfLastAckedPacketSent = Packet->SentTime;
        LossDetection->AdjustedLastAckedTime = AckTime - AckDelay;
    }
}





_IRQL_requires_max_(PASSIVE_LEVEL)
BOOLEAN
QuicLossDetectionRetransmitFrames(
    _In_ QUIC_LOSS_DETECTION* LossDetection,
    _In_ QUIC_SENT_PACKET_METADATA* Packet,
    _In_ BOOLEAN ReleasePacket
    )
{
    QUIC_CONNECTION* Connection = QuicLossDetectionGetConnection(LossDetection);
    BOOLEAN NewDataQueued = FALSE;

    for (uint8_t i = 0; i < Packet->FrameCount; i++) {
        switch (Packet->Frames[i].Type) {
        case QUIC_FRAME_PING:
            if (!Packet->Flags.IsMtuProbe) {




                QuicSendSetSendFlag(
                    &Connection->Send,
                    QUIC_CONN_SEND_FLAG_PING);
            }
            break;

        case QUIC_FRAME_RESET_STREAM:
            NewDataQueued |=
                QuicSendSetStreamSendFlag(
                    &Connection->Send,
                    Packet->Frames[i].RESET_STREAM.Stream,
                    QUIC_STREAM_SEND_FLAG_SEND_ABORT,
                    FALSE);
            break;

        case QUIC_FRAME_RELIABLE_RESET_STREAM:
            NewDataQueued |=
                QuicSendSetStreamSendFlag(
                    &Connection->Send,
                    Packet->Frames[i].RELIABLE_RESET_STREAM.Stream,
                    QUIC_STREAM_SEND_FLAG_RELIABLE_ABORT,
                    FALSE);
            break;

        case QUIC_FRAME_STOP_SENDING:
            NewDataQueued |=
                QuicSendSetStreamSendFlag(
                    &Connection->Send,
                    Packet->Frames[i].STOP_SENDING.Stream,
                    QUIC_STREAM_SEND_FLAG_RECV_ABORT,
                    FALSE);
            break;

        case QUIC_FRAME_CRYPTO:
            NewDataQueued |=
                QuicCryptoOnLoss(
                    &Connection->Crypto,
                    &Packet->Frames[i]);
            break;

        case QUIC_FRAME_STREAM:
        case QUIC_FRAME_STREAM_1:
        case QUIC_FRAME_STREAM_2:
        case QUIC_FRAME_STREAM_3:
        case QUIC_FRAME_STREAM_4:
        case QUIC_FRAME_STREAM_5:
        case QUIC_FRAME_STREAM_6:
        case QUIC_FRAME_STREAM_7:
            NewDataQueued |=
                QuicStreamOnLoss(
                    Packet->Frames[i].STREAM.Stream,
                    &Packet->Frames[i]);
            break;

        case QUIC_FRAME_MAX_DATA:
            NewDataQueued |=
                QuicSendSetSendFlag(
                    &Connection->Send,
                    QUIC_CONN_SEND_FLAG_MAX_DATA);
            break;

        case QUIC_FRAME_MAX_STREAM_DATA:
            NewDataQueued |=
                QuicSendSetStreamSendFlag(
                    &Connection->Send,
                    Packet->Frames[i].MAX_STREAM_DATA.Stream,
                    QUIC_STREAM_SEND_FLAG_MAX_DATA,
                    FALSE);
            break;

        case QUIC_FRAME_MAX_STREAMS:
            NewDataQueued |=
                QuicSendSetSendFlag(
                    &Connection->Send,
                    QUIC_CONN_SEND_FLAG_MAX_STREAMS_BIDI);
            break;

        case QUIC_FRAME_MAX_STREAMS_1:
            NewDataQueued |=
                QuicSendSetSendFlag(
                    &Connection->Send,
                    QUIC_CONN_SEND_FLAG_MAX_STREAMS_UNI);
            break;

        case QUIC_FRAME_STREAM_DATA_BLOCKED:
            NewDataQueued |=
                QuicSendSetStreamSendFlag(
                    &Connection->Send,
                    Packet->Frames[i].STREAM_DATA_BLOCKED.Stream,
                    QUIC_STREAM_SEND_FLAG_DATA_BLOCKED,
                    FALSE);
            break;

        case QUIC_FRAME_NEW_CONNECTION_ID: {
            BOOLEAN IsLastCid;
            QUIC_CID_HASH_ENTRY* SourceCid =
                QuicConnGetSourceCidFromSeq(
                    Connection,
                    Packet->Frames[i].NEW_CONNECTION_ID.Sequence,
                    FALSE,
                    &IsLastCid);
            if (SourceCid != NULL &&
                !SourceCid->CID.Acknowledged) {
                SourceCid->CID.NeedsToSend = TRUE;
                NewDataQueued |=
                    QuicSendSetSendFlag(
                        &Connection->Send,
                        QUIC_CONN_SEND_FLAG_NEW_CONNECTION_ID);
            }
            break;
        }

        case QUIC_FRAME_RETIRE_CONNECTION_ID: {
            QUIC_CID_LIST_ENTRY* DestCid =
                QuicConnGetRetiredDestCidFromSeq(
                    Connection,
                    Packet->Frames[i].RETIRE_CONNECTION_ID.Sequence,
                    FALSE);
            if (DestCid != NULL) {
                CXPLAT_DBG_ASSERT(DestCid->CID.Retired);
                QuicCidValidateUnused(&Connection->Paths, DestCid);
                DestCid->CID.NeedsToSend = TRUE;
                NewDataQueued |=
                    QuicSendSetSendFlag(
                        &Connection->Send,
                        QUIC_CONN_SEND_FLAG_RETIRE_CONNECTION_ID);
            }
            break;
        }

        case QUIC_FRAME_PATH_CHALLENGE: {
            QUIC_PATH* Path = QuicConnGetPathByID(Connection, Packet->PathId);
            if (Path != NULL && !Path->IsPeerValidated) {
                Path->SendChallenge = TRUE;
                NewDataQueued |=
                    QuicSendSetSendFlag(
                        &Connection->Send,
                        QUIC_CONN_SEND_FLAG_PATH_CHALLENGE);
            }
            break;
        }

        case QUIC_FRAME_HANDSHAKE_DONE:
            NewDataQueued |=
                QuicSendSetSendFlag(
                    &Connection->Send,
                    QUIC_CONN_SEND_FLAG_HANDSHAKE_DONE);
            break;

        case QUIC_FRAME_DATAGRAM:
        case QUIC_FRAME_DATAGRAM_1:
            if (!Packet->Flags.SuspectedLost) {
                QuicDatagramIndicateSendStateChange(
                    Connection,
                    &Packet->Frames[i].DATAGRAM.ClientContext,
                    QUIC_DATAGRAM_SEND_LOST_SUSPECT);
            }
            break;

        case QUIC_FRAME_ACK_FREQUENCY:
            if (Packet->Frames[i].ACK_FREQUENCY.Sequence == Connection->SendAckFreqSeqNum) {
                NewDataQueued |=
                    QuicSendSetSendFlag(
                        &Connection->Send,
                        QUIC_CONN_SEND_FLAG_ACK_FREQUENCY);
            }
            break;
        }
    }

    Packet->Flags.SuspectedLost = TRUE;

    if (ReleasePacket) {
        QuicSentPacketPoolReturnPacketMetadata(Packet, Connection);
    }

    return NewDataQueued;
}

_IRQL_requires_max_(PASSIVE_LEVEL)
void
QuicLossDetectionOnPacketDiscarded(
    _In_ QUIC_LOSS_DETECTION* LossDetection,
    _In_ QUIC_SENT_PACKET_METADATA* Packet,
    _In_ BOOLEAN DiscardedForLoss
    )
{
    QUIC_CONNECTION* Connection = QuicLossDetectionGetConnection(LossDetection);

    if (Packet->Flags.IsMtuProbe && DiscardedForLoss) {
        QUIC_PATH* Path = QuicConnGetPathByID(Connection, Packet->PathId);
        if (Path != NULL) {
            uint16_t PacketMtu =
                PacketSizeFromUdpPayloadSize(
                    QuicAddrGetFamily(&Path->Route.RemoteAddress),
                    Packet->PacketLength);
            QuicMtuDiscoveryProbePacketDiscarded(&Path->MtuDiscovery, Connection, PacketMtu);
        }
    }

    QuicSentPacketPoolReturnPacketMetadata(Packet, Connection);
}




_IRQL_requires_max_(PASSIVE_LEVEL)
BOOLEAN
QuicLossDetectionDetectAndHandleLostPackets(
    _In_ QUIC_LOSS_DETECTION* LossDetection,
    _In_ uint64_t TimeNow
    )
{
    QUIC_CONNECTION* Connection = QuicLossDetectionGetConnection(LossDetection);
    uint32_t LostRetransmittableBytes = 0;
    QUIC_SENT_PACKET_METADATA* Packet;

    if (LossDetection->LostPackets != NULL) {




        uint64_t TwoPto =
            QuicLossDetectionComputeProbeTimeout(
                LossDetection,
                QuicPathGetActive(&Connection->Paths),
                2);
        while ((Packet = LossDetection->LostPackets) != NULL &&
                Packet->PacketNumber < LossDetection->LargestAck &&
                CxPlatTimeDiff64(Packet->SentTime, TimeNow) > TwoPto) {
            QuicTraceLogVerbose(
                PacketTxForget,
                "[%c][TX][%llu] Forgetting",
                PtkConnPre(Connection),
                Packet->PacketNumber);
            LossDetection->LostPackets = Packet->Next;
            QuicLossDetectionOnPacketDiscarded(LossDetection, Packet, TRUE);
        }
        if (LossDetection->LostPackets == NULL) {
            LossDetection->LostPacketsTail = &LossDetection->LostPackets;
        }

        QuicLossValidate(LossDetection);
    }

    if (LossDetection->SentPackets != NULL) {








        const QUIC_PATH* Path = QuicPathGetActive(&Connection->Paths);
        uint64_t Rtt = CXPLAT_MAX(Path->SmoothedRtt, Path->LatestRttSample);
        uint64_t TimeReorderThreshold = QUIC_TIME_REORDER_THRESHOLD(Rtt);
        uint64_t LargestLostPacketNumber = 0;
        QUIC_SENT_PACKET_METADATA* PrevPacket = NULL;
        Packet = LossDetection->SentPackets;
        while (Packet != NULL) {

            BOOLEAN NonretransmittableHandshakePacket =
                !Packet->Flags.IsAckEliciting &&
                Packet->Flags.KeyType < QUIC_PACKET_KEY_1_RTT;
            QUIC_ENCRYPT_LEVEL EncryptLevel =
                QuicKeyTypeToEncryptLevel(Packet->Flags.KeyType);

            if (EncryptLevel > LossDetection->LargestAckEncryptLevel) {
                PrevPacket = Packet;
                Packet = Packet->Next;
                continue;
            }

            if (Packet->PacketNumber + QUIC_PACKET_REORDER_THRESHOLD < LossDetection->LargestAck) {
                if (!NonretransmittableHandshakePacket) {
                    QuicTraceLogVerbose(
                        PacketTxLostFack,
                        "[%c][TX][%llu] Lost: FACK %llu packets",
                        PtkConnPre(Connection),
                        Packet->PacketNumber,
                        LossDetection->LargestAck - Packet->PacketNumber);
                    QuicTraceEvent(
                        ConnPacketLost,
                        "[conn][%p][TX][%llu] %hhu Lost: %hhu",
                        Connection,
                        Packet->PacketNumber,
                        QuicPacketTraceType(Packet),
                        QUIC_TRACE_PACKET_LOSS_FACK);
                }
            } else if (Packet->PacketNumber < LossDetection->LargestAck &&
                        CxPlatTimeAtOrBefore64(Packet->SentTime + TimeReorderThreshold, TimeNow)) {
                if (!NonretransmittableHandshakePacket) {
                    QuicTraceLogVerbose(
                        PacketTxLostRack,
                        "[%c][TX][%llu] Lost: RACK %llu ms",
                        PtkConnPre(Connection),
                        Packet->PacketNumber,
                        CxPlatTimeDiff64(Packet->SentTime, TimeNow));
                    QuicTraceEvent(
                        ConnPacketLost,
                        "[conn][%p][TX][%llu] %hhu Lost: %hhu",
                        Connection,
                        Packet->PacketNumber,
                        QuicPacketTraceType(Packet),
                        QUIC_TRACE_PACKET_LOSS_RACK);
                }
            } else {
                break;
            }

            Connection->Stats.Send.SuspectedLostPackets++;
            QuicPerfCounterIncrement(
                Connection->Partition, QUIC_PERF_COUNTER_PKTS_SUSPECTED_LOST);
            if (Packet->Flags.IsAckEliciting) {
                LossDetection->PacketsInFlight--;
                LostRetransmittableBytes += Packet->PacketLength;
                QuicLossDetectionRetransmitFrames(LossDetection, Packet, FALSE);
            }

            LargestLostPacketNumber = Packet->PacketNumber;
            if (PrevPacket == NULL) {
                LossDetection->SentPackets = Packet->Next;
                if (Packet->Next == NULL) {
                    LossDetection->SentPacketsTail = &LossDetection->SentPackets;
                }
            } else {
                PrevPacket->Next = Packet->Next;
                if (Packet->Next == NULL) {
                    LossDetection->SentPacketsTail = &PrevPacket->Next;
                }
            }

            *LossDetection->LostPacketsTail = Packet;
            LossDetection->LostPacketsTail = &Packet->Next;
            Packet = Packet->Next;
            *LossDetection->LostPacketsTail = NULL;
        }

        QuicLossValidate(LossDetection);

        if (LostRetransmittableBytes > 0) {
            if (LossDetection->ProbeCount > QUIC_PERSISTENT_CONGESTION_THRESHOLD) {




                QuicConnUpdatePeerPacketTolerance(Connection, QUIC_MIN_ACK_SEND_NUMBER);
            }

            QUIC_LOSS_EVENT LossEvent = {
                .LargestPacketNumberLost = LargestLostPacketNumber,
                .LargestSentPacketNumber = LossDetection->LargestSentPacketNumber,
                .NumRetransmittableBytes = LostRetransmittableBytes,
                .PersistentCongestion =
                    LossDetection->ProbeCount > QUIC_PERSISTENT_CONGESTION_THRESHOLD
            };

            QuicCongestionControlOnDataLost(&Connection->CongestionControl, &LossEvent);



            QuicSendQueueFlush(&Connection->Send, REASON_LOSS);
        }
    }

    QuicLossValidate(LossDetection);

    return LostRetransmittableBytes > 0;
}

_IRQL_requires_max_(PASSIVE_LEVEL)
void
QuicLossDetectionDiscardPackets(
    _In_ QUIC_LOSS_DETECTION* LossDetection,
    _In_ QUIC_PACKET_KEY_TYPE KeyType
    )
{
    QUIC_CONNECTION* Connection = QuicLossDetectionGetConnection(LossDetection);
    QUIC_ENCRYPT_LEVEL EncryptLevel = QuicKeyTypeToEncryptLevel(KeyType);
    QUIC_SENT_PACKET_METADATA* PrevPacket;
    QUIC_SENT_PACKET_METADATA* Packet;
    uint32_t AckedRetransmittableBytes = 0;
    uint64_t TimeNow = CxPlatTimeUs64();

    CXPLAT_DBG_ASSERT(KeyType == QUIC_PACKET_KEY_INITIAL || KeyType == QUIC_PACKET_KEY_HANDSHAKE);





    PrevPacket = NULL;
    Packet = LossDetection->LostPackets;
    while (Packet != NULL) {
        QUIC_SENT_PACKET_METADATA* NextPacket = Packet->Next;

        if (Packet->Flags.KeyType == KeyType) {
            if (PrevPacket != NULL) {
                PrevPacket->Next = NextPacket;
                if (NextPacket == NULL) {
                    LossDetection->LostPacketsTail = &PrevPacket->Next;
                }
            } else {
                LossDetection->LostPackets = NextPacket;
                if (NextPacket == NULL) {
                    LossDetection->LostPacketsTail = &LossDetection->LostPackets;
                }
            }

            QuicTraceLogVerbose(
                PacketTxAckedImplicit,
                "[%c][TX][%llu] ACKed (implicit)",
                PtkConnPre(Connection),
                Packet->PacketNumber);
            QuicTraceEvent(
                ConnPacketACKed,
                "[conn][%p][TX][%llu] %hhu ACKed",
                Connection,
                Packet->PacketNumber,
                QuicPacketTraceType(Packet));

            QuicLossDetectionOnPacketAcknowledged(LossDetection, EncryptLevel, Packet, TRUE, TimeNow, 0);

            QuicSentPacketPoolReturnPacketMetadata(Packet, Connection);

            Packet = NextPacket;

        } else {
            PrevPacket = Packet;
            Packet = NextPacket;
        }
    }

    QuicLossValidate(LossDetection);

    PrevPacket = NULL;
    Packet = LossDetection->SentPackets;
    while (Packet != NULL) {
        QUIC_SENT_PACKET_METADATA* NextPacket = Packet->Next;

        if (Packet->Flags.KeyType == KeyType) {
            if (PrevPacket != NULL) {
                PrevPacket->Next = NextPacket;
                if (NextPacket == NULL) {
                    LossDetection->SentPacketsTail = &PrevPacket->Next;
                }
            } else {
                LossDetection->SentPackets = NextPacket;
                if (NextPacket == NULL) {
                    LossDetection->SentPacketsTail = &LossDetection->SentPackets;
                }
            }

            QuicTraceLogVerbose(
                PacketTxAckedImplicit,
                "[%c][TX][%llu] ACKed (implicit)",
                PtkConnPre(Connection),
                Packet->PacketNumber);
            QuicTraceEvent(
                ConnPacketACKed,
                "[conn][%p][TX][%llu] %hhu ACKed",
                Connection,
                Packet->PacketNumber,
                QuicPacketTraceType(Packet));

            if (Packet->Flags.IsAckEliciting) {
                LossDetection->PacketsInFlight--;
                AckedRetransmittableBytes += Packet->PacketLength;
            }

            QuicLossDetectionOnPacketAcknowledged(LossDetection, EncryptLevel, Packet, TRUE, TimeNow, 0);

            QuicSentPacketPoolReturnPacketMetadata(Packet, Connection);

            Packet = NextPacket;

        } else {
            PrevPacket = Packet;
            Packet = NextPacket;
        }
    }

    QuicLossValidate(LossDetection);

    if (AckedRetransmittableBytes > 0) {
        const QUIC_PATH* Path = QuicPathGetActive(&Connection->Paths);

        QUIC_ACK_EVENT AckEvent = {
            .IsImplicit = TRUE,
            .TimeNow = TimeNow,
            .LargestAck = LossDetection->LargestAck,
            .LargestSentPacketNumber = LossDetection->LargestSentPacketNumber,
            .NumRetransmittableBytes = AckedRetransmittableBytes,
            .SmoothedRtt = Path->SmoothedRtt,
            .MinRtt = 0,
            .OneWayDelay = Path->OneWayDelay,
            .HasLoss = FALSE,
            .AdjustedAckTime = 0,
            .AckedPackets = NULL,
            .NumTotalAckedRetransmittableBytes = 0,
            .IsLargestAckedPacketAppLimited = FALSE,
            .MinRttValid = FALSE
        };

        if (QuicCongestionControlOnDataAcknowledged(&Connection->CongestionControl, &AckEvent)) {



            QuicSendQueueFlush(&Connection->Send, REASON_CONGESTION_CONTROL);
        }
    }
}

_IRQL_requires_max_(PASSIVE_LEVEL)
void
QuicLossDetectionOnZeroRttRejected(
    _In_ QUIC_LOSS_DETECTION* LossDetection
    )
{
    QUIC_CONNECTION* Connection = QuicLossDetectionGetConnection(LossDetection);
    QUIC_SENT_PACKET_METADATA* PrevPacket;
    QUIC_SENT_PACKET_METADATA* Packet;
    uint32_t CountRetransmittableBytes = 0;





    PrevPacket = NULL;
    Packet = LossDetection->SentPackets;
    while (Packet != NULL) {
        QUIC_SENT_PACKET_METADATA* NextPacket = Packet->Next;

        if (Packet->Flags.KeyType == QUIC_PACKET_KEY_0_RTT) {
            if (PrevPacket != NULL) {
                PrevPacket->Next = NextPacket;
                if (NextPacket == NULL) {
                    LossDetection->SentPacketsTail = &PrevPacket->Next;
                }
            } else {
                LossDetection->SentPackets = NextPacket;
                if (NextPacket == NULL) {
                    LossDetection->SentPacketsTail = &LossDetection->SentPackets;
                }
            }

            QuicTraceLogVerbose(
                PacketTx0RttRejected,
                "[%c][TX][%llu] Rejected",
                PtkConnPre(Connection),
                Packet->PacketNumber);

            CXPLAT_DBG_ASSERT(Packet->Flags.IsAckEliciting);

            LossDetection->PacketsInFlight--;
            CountRetransmittableBytes += Packet->PacketLength;

            QuicLossDetectionRetransmitFrames(LossDetection, Packet, TRUE);

            Packet = NextPacket;

        } else {
            PrevPacket = Packet;
            Packet = NextPacket;
        }
    }

    QuicLossValidate(LossDetection);

    if (CountRetransmittableBytes > 0) {
        if (QuicCongestionControlOnDataInvalidated(
                &Connection->CongestionControl,
                CountRetransmittableBytes)) {



            QuicSendQueueFlush(&Connection->Send, REASON_CONGESTION_CONTROL);
        }
    }
}

_IRQL_requires_max_(PASSIVE_LEVEL)
BOOLEAN
QuicLossDetectionProcessAckBlocks(
    _In_ QUIC_LOSS_DETECTION* LossDetection,
    _In_ QUIC_PATH* Path,
    _In_ QUIC_RX_PACKET* Packet,
    _In_ QUIC_ENCRYPT_LEVEL EncryptLevel,
    _In_ uint64_t AckDelay,
    _In_ QUIC_RANGE* AckBlocks,
    _In_opt_ QUIC_ACK_ECN_EX* Ecn
    )
{
    BOOLEAN Result = TRUE;
    QUIC_SENT_PACKET_METADATA* AckedPackets = NULL;
    QUIC_SENT_PACKET_METADATA** AckedPacketsTail = &AckedPackets;

    uint32_t AckedRetransmittableBytes = 0;
    QUIC_CONNECTION* Connection = QuicLossDetectionGetConnection(LossDetection);
    uint64_t TimeNow = CxPlatTimeUs64();
    uint64_t MinRtt = UINT64_MAX;
    BOOLEAN NewLargestAck = FALSE;
    BOOLEAN NewLargestAckRetransmittable = FALSE;
    BOOLEAN NewLargestAckDifferentPath = FALSE;
    uint64_t NewLargestAckTimestamp = 0;

    QUIC_SENT_PACKET_METADATA** LostPacketsStart = &LossDetection->LostPackets;
    QUIC_SENT_PACKET_METADATA** SentPacketsStart = &LossDetection->SentPackets;
    QUIC_SENT_PACKET_METADATA* LargestAckedPacket = NULL;

    uint32_t i = 0;
    QUIC_SUBRANGE* AckBlock;
    while ((AckBlock = QuicRangeGetSafe(AckBlocks, i++)) != NULL) {




        if (Connection->Send.SkippedPacketNumber >= AckBlock->Low &&
            Connection->Send.SkippedPacketNumber <= QuicRangeGetHigh(AckBlock)) {
            QuicTraceLogConnError(
                AttackDetected,
                Connection,
                "Attack detected: Skipped packet number %llu ACKed in range [%llu, %llu]",
                Connection->Send.SkippedPacketNumber,
                AckBlock->Low,
                QuicRangeGetHigh(AckBlock));
            Result = FALSE;
            goto Exit;
        }





        if (*LostPacketsStart != NULL) {
            QUIC_SENT_PACKET_METADATA* LastLostPacket =
                CXPLAT_CONTAINING_RECORD(
                    LossDetection->LostPacketsTail, QUIC_SENT_PACKET_METADATA,
                    Next);
            if (LastLostPacket->PacketNumber < AckBlock->Low) {
                goto CheckSentPackets;
            }
            while (*LostPacketsStart && (*LostPacketsStart)->PacketNumber < AckBlock->Low) {
                LostPacketsStart = &((*LostPacketsStart)->Next);
            }

            QUIC_SENT_PACKET_METADATA** End = LostPacketsStart;
            while (*End && (*End)->PacketNumber <= QuicRangeGetHigh(AckBlock)) {
                QuicTraceLogVerbose(
                    PacketTxSpuriousLoss,
                    "[%c][TX][%llu] Spurious loss detected",
                    PtkConnPre(Connection),
                    (*End)->PacketNumber);
                Connection->Stats.Send.SpuriousLostPackets++;
                QuicPerfCounterDecrement(
                    Connection->Partition, QUIC_PERF_COUNTER_PKTS_SUSPECTED_LOST);





                End = &((*End)->Next);
            }

            if (LostPacketsStart != End) {
                *AckedPacketsTail = *LostPacketsStart;
                AckedPacketsTail = End;
                *LostPacketsStart = *End;
                *End = NULL;
                if (End == LossDetection->LostPacketsTail) {
                    LossDetection->LostPacketsTail = LostPacketsStart;
                }

                QuicLossValidate(LossDetection);
            }

            if (LossDetection->LostPackets == NULL) {




                if (QuicCongestionControlOnSpuriousCongestionEvent(
                        &Connection->CongestionControl)) {



                    QuicSendQueueFlush(&Connection->Send, REASON_CONGESTION_CONTROL);
                }
            }
        }

CheckSentPackets:



        if (*SentPacketsStart != NULL) {
            while (*SentPacketsStart && (*SentPacketsStart)->PacketNumber < AckBlock->Low) {
                SentPacketsStart = &((*SentPacketsStart)->Next);
            }

            QUIC_SENT_PACKET_METADATA** End = SentPacketsStart;
            while (*End && (*End)->PacketNumber <= QuicRangeGetHigh(AckBlock)) {

                if ((*End)->Flags.IsAckEliciting) {
                    LossDetection->PacketsInFlight--;
                    AckedRetransmittableBytes += (*End)->PacketLength;
                }
                LargestAckedPacket = *End;
                End = &((*End)->Next);
            }

            if (SentPacketsStart != End) {



                *AckedPacketsTail = *SentPacketsStart;
                AckedPacketsTail = End;
                *SentPacketsStart = *End;
                *End = NULL;
                if (End == LossDetection->SentPacketsTail) {
                    LossDetection->SentPacketsTail = SentPacketsStart;
                }

                QuicLossValidate(LossDetection);
            }
        }

        if (LargestAckedPacket != NULL &&
            LossDetection->LargestAck <= LargestAckedPacket->PacketNumber) {
            LossDetection->LargestAck = LargestAckedPacket->PacketNumber;
            if (EncryptLevel > LossDetection->LargestAckEncryptLevel) {
                LossDetection->LargestAckEncryptLevel = EncryptLevel;
            }
            NewLargestAck = TRUE;
            NewLargestAckRetransmittable = LargestAckedPacket->Flags.IsAckEliciting;
            NewLargestAckDifferentPath = Path->ID != LargestAckedPacket->PathId;
            NewLargestAckTimestamp = LargestAckedPacket->SentTime;
        }
    }

    if (AckedPackets == NULL) {



        goto Exit;
    }

    uint64_t LargestAckedPacketNum = 0;
    BOOLEAN IsLargestAckedPacketAppLimited = FALSE;
    int64_t EcnEctCounter = 0;
    QUIC_SENT_PACKET_METADATA* AckedPacketsIterator = AckedPackets;

    while (AckedPacketsIterator != NULL) {

        QUIC_SENT_PACKET_METADATA* PacketMeta = AckedPacketsIterator;
        AckedPacketsIterator = AckedPacketsIterator->Next;

        if (QuicKeyTypeToEncryptLevel(PacketMeta->Flags.KeyType) != EncryptLevel) {



            QuicTraceEvent(
                ConnError,
                "[conn][%p] ERROR, %s.",
                Connection,
                "Incorrect ACK encryption level");
            Result = FALSE;
            goto Exit;
        }

        uint64_t PacketRtt = CxPlatTimeDiff64(PacketMeta->SentTime, TimeNow);
        QuicTraceLogVerbose(
            PacketTxAcked,
            "[%c][TX][%llu] ACKed (%u.%03u ms)",
            PtkConnPre(Connection),
            PacketMeta->PacketNumber,
            (uint32_t)(PacketRtt / 1000),
            (uint32_t)(PacketRtt % 1000));
        QuicTraceEvent(
            ConnPacketACKed,
            "[conn][%p][TX][%llu] %hhu ACKed",
            Connection,
            PacketMeta->PacketNumber,
            QuicPacketTraceType(PacketMeta));

        MinRtt = CXPLAT_MIN(MinRtt, PacketRtt);

        if (LargestAckedPacketNum < PacketMeta->PacketNumber) {
            LargestAckedPacketNum = PacketMeta->PacketNumber;
            IsLargestAckedPacketAppLimited = PacketMeta->Flags.IsAppLimited;
        }

        EcnEctCounter += PacketMeta->Flags.EcnEctSet;
        QuicLossDetectionOnPacketAcknowledged(LossDetection, EncryptLevel, PacketMeta, FALSE, TimeNow, AckDelay);
    }

    QuicLossValidate(LossDetection);

    if (NewLargestAckRetransmittable && !NewLargestAckDifferentPath) {




        CXPLAT_DBG_ASSERT(MinRtt != UINT32_MAX);
        if (MinRtt >= AckDelay) {



            MinRtt -= AckDelay;
        }

        CXPLAT_DBG_ASSERT(NewLargestAckTimestamp != 0);
        QuicConnUpdateRtt(
            Connection,
            Path,
            MinRtt,
            NewLargestAckTimestamp - Connection->Stats.Timing.Start,
            Packet->SendTimestamp);
    }

    if (NewLargestAck) {
        if (Path->EcnValidationState != ECN_VALIDATION_FAILED) {




            QUIC_PACKET_SPACE* Packets = Connection->Packets[EncryptLevel];
            BOOLEAN EcnValidated = TRUE;
            int64_t EctCeDeltaSum = 0;
            if (Ecn != NULL) {
                EctCeDeltaSum += Ecn->CE_Count - Packets->EcnCeCounter;
                EctCeDeltaSum += Ecn->ECT_0_Count - Packets->EcnEctCounter;





                if (EctCeDeltaSum < 0 ||
                    EctCeDeltaSum < EcnEctCounter ||
                    Ecn->ECT_1_Count != 0 ||
                    Connection->Send.NumPacketsSentWithEct < Ecn->ECT_0_Count) {
                    EcnValidated = FALSE;
                } else {
                    BOOLEAN NewCE = Ecn->CE_Count > Packets->EcnCeCounter;
                    Packets->EcnCeCounter = Ecn->CE_Count;
                    Packets->EcnEctCounter = Ecn->ECT_0_Count;
                    if (Path->EcnValidationState <= ECN_VALIDATION_UNKNOWN) {
                        Path->EcnValidationState = ECN_VALIDATION_CAPABLE;
                        QuicTraceEvent(
                            ConnEcnCapable,
                            "[conn][%p] Ecn: IsCapable=%hu",
                            Connection,
                            TRUE);
                    }

                    if (Path->EcnValidationState == ECN_VALIDATION_CAPABLE &&
                        NewCE) {
                        QUIC_ECN_EVENT EcnEvent = {
                            .LargestPacketNumberAcked = LargestAckedPacketNum,
                            .LargestSentPacketNumber = LossDetection->LargestSentPacketNumber,
                        };
                        QuicCongestionControlOnEcn(&Connection->CongestionControl, &EcnEvent);
                    }
                }
            } else {





                if (EcnEctCounter != 0) {
                    EcnValidated = FALSE;
                }
            }

            if (!EcnValidated) {
                QuicTraceEvent(
                    ConnEcnFailed,
                    "[conn][%p][%d] ECN failed: EctCnt %llu CeCnt %llu TxEct %llu DeltaSum %lld State %hu",
                    Connection,
                    EncryptLevel,
                    Packets->EcnEctCounter, Packets->EcnCeCounter,
                    Connection->Send.NumPacketsSentWithEct,
                    EctCeDeltaSum,
                    Path->EcnValidationState);
                Path->EcnValidationState = ECN_VALIDATION_FAILED;
            }
        }






        QuicLossDetectionDetectAndHandleLostPackets(LossDetection, TimeNow);
    }

    if (NewLargestAck || AckedRetransmittableBytes > 0) {
        QUIC_ACK_EVENT AckEvent = {
            .IsImplicit = FALSE,
            .TimeNow = TimeNow,
            .LargestAck = LossDetection->LargestAck,
            .LargestSentPacketNumber = LossDetection->LargestSentPacketNumber,
            .NumRetransmittableBytes = AckedRetransmittableBytes,
            .SmoothedRtt = Path->SmoothedRtt,
            .MinRtt = MinRtt,
            .OneWayDelay = Path->OneWayDelay,
            .HasLoss = (LossDetection->LostPackets != NULL),
            .AdjustedAckTime = TimeNow - AckDelay,
            .AckedPackets = AckedPackets,
            .NumTotalAckedRetransmittableBytes = LossDetection->TotalBytesAcked,
            .IsLargestAckedPacketAppLimited = IsLargestAckedPacketAppLimited,
            .MinRttValid = TRUE,
        };

        if (QuicCongestionControlOnDataAcknowledged(&Connection->CongestionControl, &AckEvent)) {



            QuicSendQueueFlush(&Connection->Send, REASON_CONGESTION_CONTROL);
        }
    }

    LossDetection->ProbeCount = 0;

Exit:

    if (!Result) {



        QuicConnTransportError(Connection, QUIC_ERROR_PROTOCOL_VIOLATION);
    }

    AckedPacketsIterator = AckedPackets;
    while (AckedPacketsIterator != NULL) {
        QUIC_SENT_PACKET_METADATA* PacketMeta = AckedPacketsIterator;
        AckedPacketsIterator = AckedPacketsIterator->Next;
        QuicSentPacketPoolReturnPacketMetadata(PacketMeta, Connection);
    }




    QuicLossDetectionUpdateTimer(LossDetection, FALSE);

    return Result;
}

_IRQL_requires_max_(PASSIVE_LEVEL)
BOOLEAN
QuicLossDetectionProcessAckFrame(
    _In_ QUIC_LOSS_DETECTION* LossDetection,
    _In_ QUIC_PATH* Path,
    _In_ QUIC_RX_PACKET* Packet,
    _In_ QUIC_ENCRYPT_LEVEL EncryptLevel,
    _In_ QUIC_FRAME_TYPE FrameType,
    _In_ uint16_t BufferLength,
    _In_reads_bytes_(BufferLength)
        const uint8_t* const Buffer,
    _Inout_ uint16_t* Offset,
    _Out_ BOOLEAN* InvalidFrame
    )
{
    QUIC_CONNECTION* Connection = QuicLossDetectionGetConnection(LossDetection);






    uint64_t AckDelay;
    QUIC_ACK_ECN_EX Ecn;

    BOOLEAN Result =
        QuicAckFrameDecode(
            FrameType,
            BufferLength,
            Buffer,
            Offset,
            InvalidFrame,
            &Connection->DecodedAckRanges,
            &Ecn,
            &AckDelay);

    if (Result) {

        uint64_t Largest;
        if (!QuicRangeGetMaxSafe(&Connection->DecodedAckRanges, &Largest) ||
            LossDetection->LargestSentPacketNumber < Largest) {





            *InvalidFrame = TRUE;
            Result = FALSE;

        } else {

            AckDelay <<= Connection->PeerTransportParams.AckDelayExponent;

            if (!QuicLossDetectionProcessAckBlocks(
                    LossDetection,
                    Path,
                    Packet,
                    EncryptLevel,
                    AckDelay,
                    &Connection->DecodedAckRanges,
                    FrameType == QUIC_FRAME_ACK_1 ? &Ecn : NULL)) {
                Result = FALSE;
            }
        }
    }

    QuicRangeReset(&Connection->DecodedAckRanges);

    return Result;
}




_IRQL_requires_max_(PASSIVE_LEVEL)
void
QuicLossDetectionScheduleProbe(
    _In_ QUIC_LOSS_DETECTION* LossDetection
    )
{
    QUIC_CONNECTION* Connection = QuicLossDetectionGetConnection(LossDetection);

    LossDetection->ProbeCount++;
    QuicTraceLogConnInfo(
        ScheduleProbe,
        Connection,
        "probe round %hu",
        LossDetection->ProbeCount);















    uint8_t NumPackets = 2;
    QuicCongestionControlSetExemption(&Connection->CongestionControl, NumPackets);
    QuicSendQueueFlush(&Connection->Send, REASON_PROBE);
    Connection->Send.TailLossProbeNeeded = TRUE;

    if (Connection->Crypto.TlsState.WriteKey == QUIC_PACKET_KEY_1_RTT) {



        for (CXPLAT_LIST_ENTRY* Entry = Connection->Send.SendStreams.Flink;
            Entry != &Connection->Send.SendStreams;
            Entry = Entry->Flink) {

            QUIC_STREAM* Stream =
                CXPLAT_CONTAINING_RECORD(Entry, QUIC_STREAM, SendLink);
            if (QuicStreamCanSendNow(Stream, FALSE)) {
                if (--NumPackets == 0) {
                    return;
                }
            }
        }
    }





    QUIC_SENT_PACKET_METADATA* Packet = LossDetection->SentPackets;
    while (Packet != NULL) {
        if (Packet->Flags.IsAckEliciting) {
            QuicTraceLogVerbose(
                PacketTxProbeRetransmit,
                "[%c][TX][%llu] Probe Retransmit",
                PtkConnPre(Connection),
                Packet->PacketNumber);
            QuicTraceEvent(
                ConnPacketLost,
                "[conn][%p][TX][%llu] %hhu Lost: %hhu",
                Connection,
                Packet->PacketNumber,
                QuicPacketTraceType(Packet),
                QUIC_TRACE_PACKET_LOSS_PROBE);
            if (QuicLossDetectionRetransmitFrames(LossDetection, Packet, FALSE) &&
                --NumPackets == 0) {
                return;
            }
        }
        Packet = Packet->Next;
    }






    QuicSendSetSendFlag(&Connection->Send, QUIC_CONN_SEND_FLAG_PING);
}

_IRQL_requires_max_(PASSIVE_LEVEL)
void
QuicLossDetectionProcessTimerOperation(
    _In_ QUIC_LOSS_DETECTION* LossDetection
    )
{
    QUIC_CONNECTION* Connection = QuicLossDetectionGetConnection(LossDetection);

    const QUIC_SENT_PACKET_METADATA* OldestPacket =
        QuicLossDetectionOldestOutstandingPacket(LossDetection);

    if (OldestPacket == NULL &&
        (QuicConnIsServer(Connection) ||
         Connection->Crypto.TlsState.WriteKey == QUIC_PACKET_KEY_1_RTT)) {
















        return;
    }

    uint64_t TimeNow = CxPlatTimeUs64();

    if (OldestPacket != NULL &&
        CxPlatTimeDiff64(OldestPacket->SentTime, TimeNow) >=
            MS_TO_US((uint64_t)Connection->Settings.DisconnectTimeoutMs)) {






        QuicConnCloseLocally(
            Connection,
            QUIC_CLOSE_INTERNAL_SILENT | QUIC_CLOSE_QUIC_STATUS,
            (uint64_t)QUIC_STATUS_CONNECTION_TIMEOUT,
            NULL);

    } else {





        if (!QuicLossDetectionDetectAndHandleLostPackets(LossDetection, TimeNow)) {
            QuicLossDetectionScheduleProbe(LossDetection);
        }

        QuicLossDetectionUpdateTimer(LossDetection, FALSE);
    }
}

#include "main.h"
#ifdef QUIC_CLOG
#include "BbrTest.cpp.clog.h"
#endif

extern "C" {
void BbrCongestionControlInitialize(QUIC_CONGESTION_CONTROL* Cc, const QUIC_SETTINGS_INTERNAL* Settings);
uint64_t BbrCongestionControlGetBandwidth(const QUIC_CONGESTION_CONTROL* Cc);
uint32_t BbrCongestionControlGetTargetCwnd(QUIC_CONGESTION_CONTROL* Cc, uint32_t Gain);
}




enum BBR_STATE {
    BBR_STATE_STARTUP   = 0,
    BBR_STATE_DRAIN     = 1,
    BBR_STATE_PROBE_BW  = 2,
    BBR_STATE_PROBE_RTT = 3
};

enum RECOVERY_STATE {
    RECOVERY_STATE_NOT_RECOVERY = 0,
    RECOVERY_STATE_CONSERVATIVE = 1,
    RECOVERY_STATE_GROWTH       = 2
};






static void InitBbrMockConnection(
    QUIC_CONNECTION& Connection,
    uint16_t Mtu)
{
    Connection.Paths.Count = 1;
    Connection.Paths.NextPathId = 1;
    Connection.Paths.Paths[0].Mtu = Mtu;
    Connection.Paths.Paths[0].IsActive = TRUE;
    Connection.Send.NextPacketNumber = 0;
    Connection.Settings.PacingEnabled = FALSE;
    Connection.Settings.HyStartEnabled = FALSE;
    Connection.Settings.NetStatsEventEnabled = FALSE;
    Connection.Paths.Paths[0].GotFirstRttSample = FALSE;
    Connection.Paths.Paths[0].SmoothedRtt = 0;
    Connection.Paths.Paths[0].OneWayDelay = 0;
    Connection.Stats.Send.CongestionCount = 0;
    Connection.Stats.Send.PersistentCongestionCount = 0;
    Connection.Send.PeerMaxData = UINT64_MAX;
    Connection.Send.OrderedStreamBytesSent = 0;
    Connection.SendBuffer.PostedBytes = 0;
    Connection.SendBuffer.IdealBytes = 0;
    Connection.Stats.Send.TotalBytes = 0;
    Connection.LossDetection.LargestSentPacketNumber = 0;
}

static QUIC_ACK_EVENT MakeBbrAckEvent(
    uint64_t TimeNow,
    uint64_t LargestAck,
    uint64_t LargestSentPacketNumber,
    uint32_t BytesAcked,
    uint64_t SmoothedRtt = 50000,
    uint64_t MinRtt = 45000,
    BOOLEAN MinRttValid = TRUE)
{
    QUIC_ACK_EVENT Ack{};
    Ack.TimeNow = TimeNow;
    Ack.LargestAck = LargestAck;
    Ack.LargestSentPacketNumber = LargestSentPacketNumber;
    Ack.NumRetransmittableBytes = BytesAcked;
    Ack.NumTotalAckedRetransmittableBytes = BytesAcked;
    Ack.SmoothedRtt = SmoothedRtt;
    Ack.MinRtt = MinRtt;
    Ack.MinRttValid = MinRttValid;
    Ack.AdjustedAckTime = TimeNow;
    return Ack;
}

static QUIC_LOSS_EVENT MakeBbrLossEvent(
    uint32_t LostBytes,
    uint64_t LargestPacketNumberLost,
    uint64_t LargestSentPacketNumber,
    BOOLEAN PersistentCongestion = FALSE)
{
    QUIC_LOSS_EVENT Loss{};
    Loss.NumRetransmittableBytes = LostBytes;
    Loss.LargestPacketNumberLost = LargestPacketNumberLost;
    Loss.LargestSentPacketNumber = LargestSentPacketNumber;
    Loss.PersistentCongestion = PersistentCongestion;
    return Loss;
}

static QUIC_MAX_SENT_PACKET_METADATA MakeBbrPacket(
    uint16_t PacketLength,
    BOOLEAN HasLastAckedPacketInfo,
    BOOLEAN IsAppLimited,
    uint64_t TotalBytesSent,
    uint64_t SentTime,
    uint64_t LastTotalBytesSent = 0,
    uint64_t LastSentTime = 0,
    uint64_t LastTotalBytesAcked = 0,
    uint64_t LastAdjustedAckTime = 0,
    uint64_t LastAckTime = 0)
{
    QUIC_MAX_SENT_PACKET_METADATA PacketBuf{};
    auto& Pkt = PacketBuf.Metadata;
    Pkt.PacketLength = PacketLength;
    Pkt.Flags.HasLastAckedPacketInfo = HasLastAckedPacketInfo;
    Pkt.Flags.IsAppLimited = IsAppLimited;
    Pkt.TotalBytesSent = TotalBytesSent;
    Pkt.SentTime = SentTime;
    Pkt.LastAckedPacketInfo.TotalBytesSent = LastTotalBytesSent;
    Pkt.LastAckedPacketInfo.SentTime = LastSentTime;
    Pkt.LastAckedPacketInfo.TotalBytesAcked = LastTotalBytesAcked;
    Pkt.LastAckedPacketInfo.AdjustedAckTime = LastAdjustedAckTime;
    Pkt.LastAckedPacketInfo.AckTime = LastAckTime;
    Pkt.Next = NULL;
    return PacketBuf;
}




class BbrTest_DeepTest : public ::testing::Test {
protected:
    bool NetStatsCallbackInvoked = false;
    QUIC_NETWORK_STATISTICS LastNetStats = {};

    QUIC_CONNECTION Connection{};
    QUIC_SETTINGS_INTERNAL Settings{};
    QUIC_CONGESTION_CONTROL_BBR* Bbr;
    QUIC_CONGESTION_CONTROL* CC;

    static
    _IRQL_requires_max_(PASSIVE_LEVEL)
    _Function_class_(QUIC_CONNECTION_CALLBACK)
    QUIC_STATUS
    QUIC_API
    DummyConnectionCallback(
        _In_ HQUIC ,
        _In_opt_ void* Context,
        _Inout_ QUIC_CONNECTION_EVENT* Event
        )
    {
        auto* Self = static_cast<BbrTest_DeepTest*>(Context);
        if (Event->Type == QUIC_CONNECTION_EVENT_NETWORK_STATISTICS) {
            Self->NetStatsCallbackInvoked = true;
            Self->LastNetStats = Event->NETWORK_STATISTICS;
        }
        return QUIC_STATUS_SUCCESS;
    }

    void InitializeWithDefaults(
        uint32_t WindowPackets = 10,
        uint16_t Mtu = 1280,
        bool PacingEnabled = false,
        bool NetStatsEnabled = false)
    {
        Settings.InitialWindowPackets = WindowPackets;
        InitBbrMockConnection(Connection, Mtu);
        Connection.Settings.PacingEnabled = PacingEnabled ? TRUE : FALSE;
        Connection.Settings.NetStatsEventEnabled = NetStatsEnabled ? TRUE : FALSE;
        if (NetStatsEnabled) {
            Connection.ClientCallbackHandler = DummyConnectionCallback;



            Connection._.ClientContext = this;
            NetStatsCallbackInvoked = false;
            LastNetStats = {};
        }
        CC = &Connection.CongestionControl;
        BbrCongestionControlInitialize(CC, &Settings);
        Bbr = &CC->Bbr;
    }











    uint64_t PumpBandwidthSample(
        uint64_t TimeNow,
        uint64_t PacketNumber,
        uint32_t BytesAcked,
        uint64_t SendRate_BytesPerSec,
        uint64_t MinRttUs = 45000)
    {
        uint64_t SendElapsedUs = (uint64_t)BytesAcked * 1000000ULL / SendRate_BytesPerSec;


        if (SendElapsedUs == 0) SendElapsedUs = 1;

        auto PacketBuf = MakeBbrPacket(
            (uint16_t)BytesAcked, TRUE, FALSE,
            10000 + BytesAcked, TimeNow - MinRttUs,
            10000, TimeNow - MinRttUs - SendElapsedUs,
            0, TimeNow - SendElapsedUs, TimeNow - SendElapsedUs);
        auto& Packet = PacketBuf.Metadata;

        CC->QuicCongestionControlOnDataSent(CC, BytesAcked);

        QUIC_ACK_EVENT Ack = MakeBbrAckEvent(
            TimeNow, PacketNumber, PacketNumber + 1, BytesAcked,
            50000, (uint32_t)MinRttUs, TRUE);
        Ack.AckedPackets = &Packet;
        Ack.IsLargestAckedPacketAppLimited = FALSE;

        CC->QuicCongestionControlOnDataAcknowledged(CC, &Ack);
        return TimeNow;
    }











    uint64_t DriveToBtlbwFound(uint64_t StartTime = 1000000)
    {
        uint64_t TimeNow = StartTime;






        {
            auto PacketBuf = MakeBbrPacket(
                1200, TRUE, FALSE,
                12000, TimeNow,
                0, TimeNow - 100000,
                0, TimeNow - 50000, TimeNow - 50000);
            auto& Pkt = PacketBuf.Metadata;

            CC->QuicCongestionControlOnDataSent(CC, 1200);
            TimeNow += 50000;

            QUIC_ACK_EVENT Ack = MakeBbrAckEvent(TimeNow, 10, 20, 1200, 50000, 45000, TRUE);
            Ack.AckedPackets = &Pkt;
            Ack.IsLargestAckedPacketAppLimited = FALSE;
            Ack.NumTotalAckedRetransmittableBytes = 12000;
            CC->QuicCongestionControlOnDataAcknowledged(CC, &Ack);
        }






        uint64_t LargestAck = 25;
        uint64_t LargestSent = 30;

        for (int round = 0; round < 4; round++) {
            auto PacketBuf = MakeBbrPacket(
                1200, TRUE, FALSE,
                12000, TimeNow,
                0, TimeNow - 100000,
                0, TimeNow - 50000, TimeNow - 50000);
            auto& Pkt = PacketBuf.Metadata;

            CC->QuicCongestionControlOnDataSent(CC, 1200);
            TimeNow += 50000;

            QUIC_ACK_EVENT Ack = MakeBbrAckEvent(TimeNow, LargestAck, LargestSent, 1200, 50000, 45000, TRUE);
            Ack.AckedPackets = &Pkt;
            Ack.IsLargestAckedPacketAppLimited = FALSE;
            Ack.NumTotalAckedRetransmittableBytes = 12000;
            CC->QuicCongestionControlOnDataAcknowledged(CC, &Ack);

            LargestAck = LargestSent + 5;
            LargestSent += 10;

            if (Bbr->BtlbwFound) break;
        }

        return TimeNow;
    }




    void EnterRecovery(uint32_t SendBytes = 5000, uint32_t LostBytes = 1200)
    {
        CC->QuicCongestionControlOnDataSent(CC, SendBytes);
        Connection.Send.NextPacketNumber = 10;

        QUIC_LOSS_EVENT Loss = MakeBbrLossEvent(LostBytes, 5, 10);
        CC->QuicCongestionControlOnDataLost(CC, &Loss);
    }






    uint64_t DriveToProbeRtt()
    {
        CC->QuicCongestionControlOnDataSent(CC, 2000);
        QUIC_ACK_EVENT Ack1 = MakeBbrAckEvent(1000000, 1, 2, 2000, 50000, 30000, TRUE);
        CC->QuicCongestionControlOnDataAcknowledged(CC, &Ack1);

        CC->QuicCongestionControlOnDataSent(CC, 1000);
        uint64_t ExpiredTime = 1000000 + 11000000;
        QUIC_ACK_EVENT Ack2 = MakeBbrAckEvent(ExpiredTime, 3, 4, 1000, 50000, 35000, TRUE);
        CC->QuicCongestionControlOnDataAcknowledged(CC, &Ack2);
        return ExpiredTime;
    }
};





















TEST_F(BbrTest_DeepTest, OnDataLost_EnterRecovery)
{
    InitializeWithDefaults();

    CC->QuicCongestionControlOnDataSent(CC, 5000);
    Connection.Send.NextPacketNumber = 10;

    QUIC_LOSS_EVENT Loss = MakeBbrLossEvent(1200, 5, 10);
    CC->QuicCongestionControlOnDataLost(CC, &Loss);

    ASSERT_EQ(Bbr->RecoveryState, (uint32_t)RECOVERY_STATE_CONSERVATIVE);
    ASSERT_TRUE(Bbr->EndOfRecoveryValid);
    ASSERT_EQ(Bbr->BytesInFlight, 5000u - 1200u);
}







TEST_F(BbrTest_DeepTest, OnDataLost_PersistentCongestion)
{
    InitializeWithDefaults();
    const uint16_t DatagramPayloadLength =
        QuicPathGetDatagramPayloadSize(&Connection.Paths.Paths[0]);
    uint32_t MinCW = 4 * DatagramPayloadLength;

    CC->QuicCongestionControlOnDataSent(CC, 10000);
    Connection.Send.NextPacketNumber = 10;

    QUIC_LOSS_EVENT Loss = MakeBbrLossEvent(3000, 5, 10, TRUE);
    CC->QuicCongestionControlOnDataLost(CC, &Loss);

    ASSERT_EQ(Bbr->RecoveryWindow, MinCW);
    ASSERT_EQ(Connection.Stats.Send.PersistentCongestionCount, 1u);
    ASSERT_EQ(Bbr->RecoveryState, (uint32_t)RECOVERY_STATE_CONSERVATIVE);
}







TEST_F(BbrTest_DeepTest, OnDataLost_NonPersistent)
{
    InitializeWithDefaults();
    const uint16_t DatagramPayloadLength =
        QuicPathGetDatagramPayloadSize(&Connection.Paths.Paths[0]);
    uint32_t MinCW = 4 * DatagramPayloadLength;

    CC->QuicCongestionControlOnDataSent(CC, 10000);
    Connection.Send.NextPacketNumber = 10;

    QUIC_LOSS_EVENT Loss = MakeBbrLossEvent(1200, 5, 10, FALSE);
    CC->QuicCongestionControlOnDataLost(CC, &Loss);



    uint32_t BIF = 10000u - 1200u;
    uint32_t RW = (BIF > MinCW) ? BIF : MinCW;
    uint32_t ExpectedRW = (RW > 1200u + MinCW) ? RW - 1200u : MinCW;
    ASSERT_EQ(Bbr->RecoveryWindow, ExpectedRW);
    ASSERT_EQ(Connection.Stats.Send.CongestionCount, 1u);
}







TEST_F(BbrTest_DeepTest, OnDataLost_AlreadyInRecovery)
{
    InitializeWithDefaults();

    CC->QuicCongestionControlOnDataSent(CC, 10000);
    Connection.Send.NextPacketNumber = 10;


    QUIC_LOSS_EVENT Loss1 = MakeBbrLossEvent(1200, 5, 10);
    CC->QuicCongestionControlOnDataLost(CC, &Loss1);
    ASSERT_EQ(Bbr->RecoveryState, (uint32_t)RECOVERY_STATE_CONSERVATIVE);


    QUIC_LOSS_EVENT Loss2 = MakeBbrLossEvent(600, 8, 10);
    CC->QuicCongestionControlOnDataLost(CC, &Loss2);


    ASSERT_EQ(Bbr->RecoveryState, (uint32_t)RECOVERY_STATE_CONSERVATIVE);





    const uint16_t DatagramPayloadLength =
        QuicPathGetDatagramPayloadSize(&Connection.Paths.Paths[0]);
    uint32_t MinCW = 4 * DatagramPayloadLength;

    uint32_t RW1 = (8800u > 1200u + MinCW) ? 8800u - 1200u : MinCW;

    uint32_t ExpectedRW = (RW1 > 600u + MinCW) ? RW1 - 600u : MinCW;
    ASSERT_EQ(Bbr->RecoveryWindow, ExpectedRW);
}







TEST_F(BbrTest_DeepTest, OnDataAcknowledged_MinRttUpdate)
{
    InitializeWithDefaults();

    CC->QuicCongestionControlOnDataSent(CC, 5000);

    QUIC_ACK_EVENT Ack = MakeBbrAckEvent(1050000, 5, 10, 1200, 50000, 30000, TRUE);
    CC->QuicCongestionControlOnDataAcknowledged(CC, &Ack);

    ASSERT_EQ(Bbr->MinRtt, 30000u);
    ASSERT_TRUE(Bbr->MinRttTimestampValid);
}







TEST_F(BbrTest_DeepTest, OnDataAcknowledged_MinRttExpired)
{
    InitializeWithDefaults();


    CC->QuicCongestionControlOnDataSent(CC, 5000);
    QUIC_ACK_EVENT Ack1 = MakeBbrAckEvent(1000000, 1, 2, 1200, 50000, 30000, TRUE);
    CC->QuicCongestionControlOnDataAcknowledged(CC, &Ack1);
    ASSERT_EQ(Bbr->MinRtt, 30000u);


    CC->QuicCongestionControlOnDataSent(CC, 5000);
    uint64_t ExpiredTime = 1000000 + 11000000;
    QUIC_ACK_EVENT Ack2 = MakeBbrAckEvent(ExpiredTime, 3, 4, 1200, 50000, 50000, TRUE);
    CC->QuicCongestionControlOnDataAcknowledged(CC, &Ack2);


    ASSERT_EQ(Bbr->MinRtt, 50000u);
}






TEST_F(BbrTest_DeepTest, OnDataAcknowledged_MinRttNotValid)
{
    InitializeWithDefaults();

    CC->QuicCongestionControlOnDataSent(CC, 5000);

    QUIC_ACK_EVENT Ack = MakeBbrAckEvent(1050000, 5, 10, 1200, 50000, 30000, FALSE);
    CC->QuicCongestionControlOnDataAcknowledged(CC, &Ack);


    ASSERT_EQ(Bbr->MinRtt, UINT64_MAX);
}







TEST_F(BbrTest_DeepTest, OnDataAcknowledged_MinRttNoUpdate)
{
    InitializeWithDefaults();


    CC->QuicCongestionControlOnDataSent(CC, 5000);
    QUIC_ACK_EVENT Ack1 = MakeBbrAckEvent(1000000, 1, 2, 1200, 50000, 30000, TRUE);
    CC->QuicCongestionControlOnDataAcknowledged(CC, &Ack1);
    ASSERT_EQ(Bbr->MinRtt, 30000u);


    CC->QuicCongestionControlOnDataSent(CC, 5000);
    QUIC_ACK_EVENT Ack2 = MakeBbrAckEvent(2000000, 3, 4, 1200, 50000, 40000, TRUE);
    CC->QuicCongestionControlOnDataAcknowledged(CC, &Ack2);


    ASSERT_EQ(Bbr->MinRtt, 30000u);
}






TEST_F(BbrTest_DeepTest, OnDataAcknowledged_NewRoundTrip)
{
    InitializeWithDefaults();

    CC->QuicCongestionControlOnDataSent(CC, 5000);

    QUIC_ACK_EVENT Ack = MakeBbrAckEvent(1050000, 5, 10, 1200);
    CC->QuicCongestionControlOnDataAcknowledged(CC, &Ack);


    ASSERT_TRUE(Bbr->EndOfRoundTripValid);
    ASSERT_EQ(Bbr->RoundTripCounter, 1u);
}







TEST_F(BbrTest_DeepTest, OnDataAcknowledged_RecoveryExit)
{
    InitializeWithDefaults();

    CC->QuicCongestionControlOnDataSent(CC, 10000);
    Connection.Send.NextPacketNumber = 10;


    QUIC_LOSS_EVENT Loss = MakeBbrLossEvent(1200, 5, 10);
    CC->QuicCongestionControlOnDataLost(CC, &Loss);
    ASSERT_EQ(Bbr->RecoveryState, (uint32_t)RECOVERY_STATE_CONSERVATIVE);


    Connection.Send.NextPacketNumber = 20;
    CC->QuicCongestionControlOnDataSent(CC, 5000);

    QUIC_ACK_EVENT Ack = MakeBbrAckEvent(1200000, 15, 25, 1200);
    Ack.HasLoss = FALSE;
    CC->QuicCongestionControlOnDataAcknowledged(CC, &Ack);

    ASSERT_EQ(Bbr->RecoveryState, (uint32_t)RECOVERY_STATE_NOT_RECOVERY);
}








TEST_F(BbrTest_DeepTest, OnDataAcknowledged_RecoveryStayUpdateWindow)
{
    InitializeWithDefaults();

    CC->QuicCongestionControlOnDataSent(CC, 10000);
    Connection.Send.NextPacketNumber = 10;


    QUIC_LOSS_EVENT Loss = MakeBbrLossEvent(1200, 5, 10);
    CC->QuicCongestionControlOnDataLost(CC, &Loss);


    QUIC_ACK_EVENT Ack = MakeBbrAckEvent(1100000, 3, 12, 1200);
    Ack.HasLoss = TRUE;
    CC->QuicCongestionControlOnDataAcknowledged(CC, &Ack);


    ASSERT_EQ(Bbr->RecoveryState, (uint32_t)RECOVERY_STATE_CONSERVATIVE);



    uint32_t BytesAfterLoss = 10000u - 1200u;
    ASSERT_EQ(Bbr->RecoveryWindow, BytesAfterLoss);
}







TEST_F(BbrTest_DeepTest, OnDataAcknowledged_TransitToProbeRtt)
{
    InitializeWithDefaults();
    DriveToProbeRtt();
    ASSERT_EQ(Bbr->BbrState, (uint32_t)BBR_STATE_PROBE_RTT);
}








TEST_F(BbrTest_DeepTest, OnDataAcknowledged_ExitingQuiescenceSuppressesProbeRtt)
{
    InitializeWithDefaults();


    CC->QuicCongestionControlOnDataSent(CC, 5000);
    QUIC_ACK_EVENT Ack1 = MakeBbrAckEvent(1000000, 1, 2, 1200, 50000, 30000, TRUE);
    CC->QuicCongestionControlOnDataAcknowledged(CC, &Ack1);



    uint32_t Remaining = Bbr->BytesInFlight;
    CC->QuicCongestionControlOnDataSent(CC, Remaining);
    QUIC_ACK_EVENT AckAll = MakeBbrAckEvent(1050000, 5, 6, Remaining * 2);
    CC->QuicCongestionControlOnDataAcknowledged(CC, &AckAll);
    ASSERT_EQ(Bbr->BytesInFlight, 0u);

    CC->QuicCongestionControlSetAppLimited(CC);


    CC->QuicCongestionControlOnDataSent(CC, 5000);
    uint64_t ExpiredTime = 1000000 + 11000000;
    QUIC_ACK_EVENT Ack2 = MakeBbrAckEvent(ExpiredTime, 10, 12, 1200, 50000, 35000, TRUE);
    CC->QuicCongestionControlOnDataAcknowledged(CC, &Ack2);


    ASSERT_FALSE(Bbr->ExitingQuiescence);

    ASSERT_EQ(Bbr->BbrState, (uint32_t)BBR_STATE_STARTUP);
}







TEST_F(BbrTest_DeepTest, OnDataAcknowledged_BtlbwFoundDetection)
{
    InitializeWithDefaults();
    DriveToBtlbwFound();

    ASSERT_TRUE(Bbr->BtlbwFound);
}







TEST_F(BbrTest_DeepTest, OnDataAcknowledged_StartupToDrain)
{
    InitializeWithDefaults();
    uint64_t TimeNow = 1000000;


    {
        auto PacketBuf = MakeBbrPacket(
            1200, TRUE, FALSE,
            12000, TimeNow,
            0, TimeNow - 100000,
            0, TimeNow - 50000, TimeNow - 50000);
        auto& Pkt = PacketBuf.Metadata;

        CC->QuicCongestionControlOnDataSent(CC, 1200);
        TimeNow += 50000;

        QUIC_ACK_EVENT Ack = MakeBbrAckEvent(TimeNow, 10, 20, 1200, 50000, 45000, TRUE);
        Ack.AckedPackets = &Pkt;
        Ack.IsLargestAckedPacketAppLimited = FALSE;
        Ack.NumTotalAckedRetransmittableBytes = 12000;
        CC->QuicCongestionControlOnDataAcknowledged(CC, &Ack);
    }


    uint64_t LargestAck = 25;
    uint64_t LargestSent = 30;

    for (int round = 0; round < 4; round++) {
        auto PacketBuf = MakeBbrPacket(
            1200, TRUE, FALSE,
            12000, TimeNow,
            0, TimeNow - 100000,
            0, TimeNow - 50000, TimeNow - 50000);
        auto& Pkt = PacketBuf.Metadata;

        CC->QuicCongestionControlOnDataSent(CC, 1200);



        if (round == 3 || (round >= 2 && Bbr->SlowStartupRoundCounter >= 2)) {
            CC->QuicCongestionControlOnDataSent(CC, 100000);
        }

        TimeNow += 50000;

        QUIC_ACK_EVENT Ack = MakeBbrAckEvent(TimeNow, LargestAck, LargestSent, 1200, 50000, 45000, TRUE);
        Ack.AckedPackets = &Pkt;
        Ack.IsLargestAckedPacketAppLimited = FALSE;
        Ack.NumTotalAckedRetransmittableBytes = 12000;
        CC->QuicCongestionControlOnDataAcknowledged(CC, &Ack);

        LargestAck = LargestSent + 5;
        LargestSent += 10;

        if (Bbr->BtlbwFound) break;
    }

    ASSERT_EQ(Bbr->BbrState, (uint32_t)BBR_STATE_DRAIN);
}







TEST_F(BbrTest_DeepTest, OnDataAcknowledged_DrainToProbeBw)
{
    InitializeWithDefaults();

    DriveToBtlbwFound();


    ASSERT_EQ(Bbr->BbrState, (uint32_t)BBR_STATE_PROBE_BW);
}








TEST_F(BbrTest_DeepTest, HandleAckInProbeRtt_StartTimer)
{
    InitializeWithDefaults();
    uint64_t ExpiredTime = DriveToProbeRtt();

    CC->QuicCongestionControlOnDataSent(CC, 100);
    QUIC_ACK_EVENT ProbeAck = MakeBbrAckEvent(ExpiredTime + 1000, 7, 8, 100);
    CC->QuicCongestionControlOnDataAcknowledged(CC, &ProbeAck);

    ASSERT_TRUE(Bbr->ProbeRttEndTimeValid);
}








TEST_F(BbrTest_DeepTest, HandleAckInProbeRtt_ExitToStartup)
{
    InitializeWithDefaults();

    uint64_t ExpiredTime = DriveToProbeRtt();
    ASSERT_EQ(Bbr->BbrState, (uint32_t)BBR_STATE_PROBE_RTT);

    uint64_t T = ExpiredTime;
    for (int i = 0; i < 20; i++) {
        T += 50000;
        CC->QuicCongestionControlOnDataSent(CC, 100);
        QUIC_ACK_EVENT Ack = MakeBbrAckEvent(T, 10 + i, 20 + i, 100);
        CC->QuicCongestionControlOnDataAcknowledged(CC, &Ack);

        if (Bbr->BbrState != (uint32_t)BBR_STATE_PROBE_RTT) break;
    }

    ASSERT_EQ(Bbr->BbrState, (uint32_t)BBR_STATE_STARTUP);
}








TEST_F(BbrTest_DeepTest, HandleAckInProbeRtt_ExitToProbeBw)
{
    InitializeWithDefaults();


    uint64_t TimeNow = DriveToBtlbwFound();


    for (int i = 0; i < 20; i++) {
        TimeNow += 50000;
        CC->QuicCongestionControlOnDataSent(CC, 1200);
        QUIC_ACK_EVENT Ack = MakeBbrAckEvent(TimeNow, 200 + i, 210 + i, 1200);
        CC->QuicCongestionControlOnDataAcknowledged(CC, &Ack);
        if (Bbr->BbrState == (uint32_t)BBR_STATE_PROBE_BW) break;
    }


    uint64_t ExpiredTime = TimeNow + 11000000;
    CC->QuicCongestionControlOnDataSent(CC, 1000);
    QUIC_ACK_EVENT AckExpired = MakeBbrAckEvent(ExpiredTime, 300, 310, 1000, 50000, 35000, TRUE);
    CC->QuicCongestionControlOnDataAcknowledged(CC, &AckExpired);

    ASSERT_EQ(Bbr->BbrState, (uint32_t)BBR_STATE_PROBE_RTT);

    uint64_t T = ExpiredTime;
    for (int i = 0; i < 30; i++) {
        T += 50000;
        CC->QuicCongestionControlOnDataSent(CC, 100);
        QUIC_ACK_EVENT Ack = MakeBbrAckEvent(T, 400 + i, 410 + i, 100);
        CC->QuicCongestionControlOnDataAcknowledged(CC, &Ack);
        if (Bbr->BbrState != (uint32_t)BBR_STATE_PROBE_RTT) break;
    }

    ASSERT_EQ(Bbr->BbrState, (uint32_t)BBR_STATE_PROBE_BW);
}







TEST_F(BbrTest_DeepTest, BtlbwFound_BandwidthGrowingResetsCounter)
{
    InitializeWithDefaults();

    uint64_t TimeNow = 1000000;
    uint64_t PktNum = 1;
    uint64_t Rate = 500000;


    for (int i = 0; i < 5; i++) {
        Rate = Rate * 2;
        TimeNow += 50000;
        PumpBandwidthSample(TimeNow, PktNum++, 1200, Rate, 45000);
    }


    ASSERT_FALSE(Bbr->BtlbwFound);
    ASSERT_EQ(Bbr->BbrState, (uint32_t)BBR_STATE_STARTUP);
    ASSERT_EQ(Bbr->SlowStartupRoundCounter, 0u);
}








TEST_F(BbrTest_DeepTest, RecoveryWindow_GrowthAddsBytes)
{
    InitializeWithDefaults();

    CC->QuicCongestionControlOnDataSent(CC, 10000);
    Connection.Send.NextPacketNumber = 10;


    QUIC_LOSS_EVENT Loss = MakeBbrLossEvent(1200, 5, 10);
    CC->QuicCongestionControlOnDataLost(CC, &Loss);


    Connection.Send.NextPacketNumber = 20;
    CC->QuicCongestionControlOnDataSent(CC, 5000);

    QUIC_ACK_EVENT Ack = MakeBbrAckEvent(1100000, 15, 25, 2000);
    Ack.HasLoss = TRUE;
    CC->QuicCongestionControlOnDataAcknowledged(CC, &Ack);

    ASSERT_EQ(Bbr->RecoveryState, (uint32_t)RECOVERY_STATE_GROWTH);




    uint32_t BifAfterLoss = 10000u - 1200u;
    uint32_t BifNow = BifAfterLoss + 5000u - 2000u;
    uint32_t ExpectedRW = BifAfterLoss + 2000u;
    if (BifNow + 2000u > ExpectedRW) ExpectedRW = BifNow + 2000u;
    ASSERT_EQ(Bbr->RecoveryWindow, ExpectedRW);
}
















TEST_F(BbrTest_DeepTest, CanSend_BelowCW)
{
    InitializeWithDefaults();
    ASSERT_TRUE(CC->QuicCongestionControlCanSend(CC));
}







TEST_F(BbrTest_DeepTest, CanSend_WithExemptions)
{
    InitializeWithDefaults();
    uint32_t CW = CC->QuicCongestionControlGetCongestionWindow(CC);

    CC->QuicCongestionControlSetExemption(CC, 5);
    CC->QuicCongestionControlOnDataSent(CC, CW);



    ASSERT_TRUE(CC->QuicCongestionControlCanSend(CC));
}







TEST_F(BbrTest_DeepTest, GetSendAllowance_CcBlocked)
{
    InitializeWithDefaults();
    uint32_t CW = CC->QuicCongestionControlGetCongestionWindow(CC);

    CC->QuicCongestionControlOnDataSent(CC, CW);

    uint32_t Allowance = CC->QuicCongestionControlGetSendAllowance(CC, 1000, TRUE);
    ASSERT_EQ(Allowance, 0u);
}







TEST_F(BbrTest_DeepTest, GetSendAllowance_NoPacing_TimeSinceLastSendInvalid)
{
    InitializeWithDefaults();
    CC->QuicCongestionControlOnDataSent(CC, 1000);

    uint32_t Allowance = CC->QuicCongestionControlGetSendAllowance(CC, 0, FALSE);
    uint32_t CW = CC->QuicCongestionControlGetCongestionWindow(CC);
    ASSERT_EQ(Allowance, CW - 1000u);
}







TEST_F(BbrTest_DeepTest, GetSendAllowance_PacingDisabled)
{
    InitializeWithDefaults(10, 1280, false);
    CC->QuicCongestionControlOnDataSent(CC, 1000);

    uint32_t Allowance = CC->QuicCongestionControlGetSendAllowance(CC, 50000, TRUE);
    uint32_t CW = CC->QuicCongestionControlGetCongestionWindow(CC);
    ASSERT_EQ(Allowance, CW - 1000u);
}






TEST_F(BbrTest_DeepTest, GetCongestionWindow_Normal)
{
    InitializeWithDefaults();
    uint32_t CW = CC->QuicCongestionControlGetCongestionWindow(CC);
    ASSERT_EQ(CW, Bbr->CongestionWindow);
}







TEST_F(BbrTest_DeepTest, GetCongestionWindow_InRecovery)
{
    InitializeWithDefaults();
    const uint16_t DatagramPayloadLength =
        QuicPathGetDatagramPayloadSize(&Connection.Paths.Paths[0]);
    uint32_t MinCW = 4 * DatagramPayloadLength;

    EnterRecovery();

    uint32_t CW = CC->QuicCongestionControlGetCongestionWindow(CC);
    ASSERT_EQ(CW, MinCW);
}







TEST_F(BbrTest_DeepTest, GetCongestionWindow_ProbeRtt)
{
    InitializeWithDefaults();
    const uint16_t DatagramPayloadLength =
        QuicPathGetDatagramPayloadSize(&Connection.Paths.Paths[0]);
    uint32_t MinCW = 4 * DatagramPayloadLength;

    DriveToProbeRtt();
    ASSERT_EQ(Bbr->BbrState, (uint32_t)BBR_STATE_PROBE_RTT);

    uint32_t CW = CC->QuicCongestionControlGetCongestionWindow(CC);
    ASSERT_EQ(CW, MinCW);
}






TEST_F(BbrTest_DeepTest, GetNetworkStatistics)
{
    InitializeWithDefaults();

    CC->QuicCongestionControlOnDataSent(CC, 5000);

    QUIC_NETWORK_STATISTICS Stats{};
    CC->QuicCongestionControlGetNetworkStatistics(&Connection, CC, &Stats);

    ASSERT_EQ(Stats.BytesInFlight, 5000u);
    ASSERT_EQ(Stats.CongestionWindow, CC->QuicCongestionControlGetCongestionWindow(CC));
}






TEST_F(BbrTest_DeepTest, SpuriousCongestionEvent_ReturnsFalse)
{
    InitializeWithDefaults();
    BOOLEAN Result = CC->QuicCongestionControlOnSpuriousCongestionEvent(CC);
    ASSERT_FALSE(Result);
}






TEST_F(BbrTest_DeepTest, LogOutFlowStatus_NoCrash)
{
    InitializeWithDefaults();
    CC->QuicCongestionControlLogOutFlowStatus(CC);
}







TEST_F(BbrTest_DeepTest, UpdateBlockedState_BecameBlocked)
{
    InitializeWithDefaults();
    ASSERT_TRUE(CC->QuicCongestionControlCanSend(CC));

    uint32_t CW = CC->QuicCongestionControlGetCongestionWindow(CC);

    CC->QuicCongestionControlOnDataSent(CC, CW);
    ASSERT_FALSE(CC->QuicCongestionControlCanSend(CC));
}






TEST_F(BbrTest_DeepTest, UpdateBlockedState_BecameUnblocked)
{
    InitializeWithDefaults();
    uint32_t CW = CC->QuicCongestionControlGetCongestionWindow(CC);

    CC->QuicCongestionControlOnDataSent(CC, CW);
    ASSERT_FALSE(CC->QuicCongestionControlCanSend(CC));

    QUIC_ACK_EVENT Ack = MakeBbrAckEvent(1050000, 5, 10, CW / 2);
    BOOLEAN Unblocked = CC->QuicCongestionControlOnDataAcknowledged(CC, &Ack);
    ASSERT_TRUE(Unblocked);
    ASSERT_TRUE(CC->QuicCongestionControlCanSend(CC));
}







TEST_F(BbrTest_DeepTest, SetAppLimited_BelowCW)
{
    InitializeWithDefaults();
    CC->QuicCongestionControlSetAppLimited(CC);
    ASSERT_TRUE(CC->QuicCongestionControlIsAppLimited(CC));
}







TEST_F(BbrTest_DeepTest, SetAppLimited_AboveCW)
{
    InitializeWithDefaults();
    uint32_t CW = CC->QuicCongestionControlGetCongestionWindow(CC);


    CC->QuicCongestionControlSetExemption(CC, 10);
    CC->QuicCongestionControlOnDataSent(CC, CW + 1000);

    CC->QuicCongestionControlSetAppLimited(CC);
    ASSERT_FALSE(CC->QuicCongestionControlIsAppLimited(CC));
}






TEST_F(BbrTest_DeepTest, SetExemption_GetExemptions)
{
    InitializeWithDefaults();
    ASSERT_EQ(CC->QuicCongestionControlGetExemptions(CC), 0u);

    CC->QuicCongestionControlSetExemption(CC, 5);
    ASSERT_EQ(CC->QuicCongestionControlGetExemptions(CC), 5u);
}







TEST_F(BbrTest_DeepTest, GetBytesInFlightMax)
{
    InitializeWithDefaults();
    CC->QuicCongestionControlOnDataSent(CC, 20000);
    ASSERT_EQ(CC->QuicCongestionControlGetBytesInFlightMax(CC), 20000u);
}






TEST_F(BbrTest_DeepTest, OnDataSent_DecrementExemptions)
{
    InitializeWithDefaults();
    CC->QuicCongestionControlSetExemption(CC, 3);
    ASSERT_EQ(CC->QuicCongestionControlGetExemptions(CC), 3u);

    CC->QuicCongestionControlOnDataSent(CC, 1200);
    ASSERT_EQ(CC->QuicCongestionControlGetExemptions(CC), 2u);

    CC->QuicCongestionControlOnDataSent(CC, 1200);
    ASSERT_EQ(CC->QuicCongestionControlGetExemptions(CC), 1u);
}






TEST_F(BbrTest_DeepTest, OnDataSent_NoExemptionDecrement)
{
    InitializeWithDefaults();
    CC->QuicCongestionControlSetExemption(CC, 1);
    ASSERT_EQ(CC->QuicCongestionControlGetExemptions(CC), 1u);

    CC->QuicCongestionControlOnDataSent(CC, 1200);
    ASSERT_EQ(CC->QuicCongestionControlGetExemptions(CC), 0u);


    CC->QuicCongestionControlOnDataSent(CC, 1200);
    ASSERT_EQ(CC->QuicCongestionControlGetExemptions(CC), 0u);
}







TEST_F(BbrTest_DeepTest, OnDataInvalidated_BecomesUnblocked)
{
    InitializeWithDefaults();
    uint32_t CW = CC->QuicCongestionControlGetCongestionWindow(CC);

    CC->QuicCongestionControlOnDataSent(CC, CW);
    ASSERT_FALSE(CC->QuicCongestionControlCanSend(CC));

    BOOLEAN Result = CC->QuicCongestionControlOnDataInvalidated(CC, CW / 2);
    ASSERT_TRUE(CC->QuicCongestionControlCanSend(CC));
    ASSERT_TRUE(Result);
}


















TEST_F(BbrTest_DeepTest, GetSendAllowance_MinRttMax)
{
    InitializeWithDefaults(10, 1280, true);
    CC->QuicCongestionControlOnDataSent(CC, 1000);

    ASSERT_FALSE(Bbr->MinRttTimestampValid);
    ASSERT_EQ(Bbr->MinRtt, UINT64_MAX);

    uint32_t Allowance = CC->QuicCongestionControlGetSendAllowance(CC, 50000, TRUE);
    uint32_t Expected = Bbr->CongestionWindow - Bbr->BytesInFlight;
    ASSERT_EQ(Allowance, Expected);
}






TEST_F(BbrTest_DeepTest, GetTargetCwnd_NoMinRttSample)
{
    InitializeWithDefaults(10, 1280, true);

    auto PacketBuf = MakeBbrPacket(
        1200, TRUE, FALSE,
        20000, 1000000,
        10000, 984000,
        5000, 1034000, 1034000);
    auto& Packet = PacketBuf.Metadata;

    CC->QuicCongestionControlOnDataSent(CC, 1200);

    QUIC_ACK_EVENT Ack = MakeBbrAckEvent(1050000, 5, 10, 1200, 50000, 45000, FALSE);
    Ack.AckedPackets = &Packet;
    Ack.AdjustedAckTime = 1050000;
    Ack.NumTotalAckedRetransmittableBytes = 15000;
    CC->QuicCongestionControlOnDataAcknowledged(CC, &Ack);

    ASSERT_GT(BbrCongestionControlGetBandwidth(CC), 0u);
    ASSERT_FALSE(Bbr->MinRttTimestampValid);
    ASSERT_EQ(Bbr->MinRtt, UINT64_MAX);
    ASSERT_EQ(Bbr->BbrState, (uint32_t)BBR_STATE_STARTUP);

    const uint32_t HighGain = 739;
    const uint32_t GainUnit = 256;
    const uint32_t ExpectedTargetCwnd =
        (uint32_t)((uint64_t)HighGain * Bbr->InitialCongestionWindow / GainUnit);
    ASSERT_EQ(
        BbrCongestionControlGetTargetCwnd(CC, HighGain),
        ExpectedTargetCwnd);
}







TEST_F(BbrTest_DeepTest, GetSendAllowance_MinRttBelowPacingInterval)
{
    InitializeWithDefaults(10, 1280, true);


    CC->QuicCongestionControlOnDataSent(CC, 5000);
    QUIC_ACK_EVENT Ack = MakeBbrAckEvent(1050000, 1, 2, 1200, 50000, 500, TRUE);
    CC->QuicCongestionControlOnDataAcknowledged(CC, &Ack);
    ASSERT_EQ(Bbr->MinRtt, 500u);

    CC->QuicCongestionControlOnDataSent(CC, 1000);
    uint32_t Allowance = CC->QuicCongestionControlGetSendAllowance(CC, 50000, TRUE);
    uint32_t CW = CC->QuicCongestionControlGetCongestionWindow(CC);
    ASSERT_EQ(Allowance, CW - Bbr->BytesInFlight);
}








TEST_F(BbrTest_DeepTest, GetSendAllowance_StartupPacing)
{
    InitializeWithDefaults(10, 1280, true);


    CC->QuicCongestionControlOnDataSent(CC, 5000);
    QUIC_ACK_EVENT Ack = MakeBbrAckEvent(1050000, 1, 2, 1200, 50000, 5000, TRUE);
    CC->QuicCongestionControlOnDataAcknowledged(CC, &Ack);
    ASSERT_EQ(Bbr->MinRtt, 5000u);
    ASSERT_EQ(Bbr->BbrState, (uint32_t)BBR_STATE_STARTUP);


    uint32_t Allowance = CC->QuicCongestionControlGetSendAllowance(CC, 10000, TRUE);


    uint32_t CW = Bbr->CongestionWindow;
    uint32_t Expected = CW >> 2;
    ASSERT_EQ(Allowance, Expected);
}







TEST_F(BbrTest_DeepTest, GetSendAllowance_CappedByQuarter)
{
    InitializeWithDefaults(10, 1280, true);


    CC->QuicCongestionControlOnDataSent(CC, 5000);
    QUIC_ACK_EVENT Ack = MakeBbrAckEvent(1050000, 1, 2, 5000, 50000, 5000, TRUE);
    CC->QuicCongestionControlOnDataAcknowledged(CC, &Ack);


    uint32_t Allowance = CC->QuicCongestionControlGetSendAllowance(CC, 10000000, TRUE);
    uint32_t CW = Bbr->CongestionWindow;
    uint32_t Expected = CW >> 2;
    ASSERT_EQ(Allowance, Expected);
}







TEST_F(BbrTest_DeepTest, GetSendAllowance_NonStartupPacing)
{
    InitializeWithDefaults(10, 1280, true);


    uint64_t TimeNow = DriveToBtlbwFound();

    for (int i = 0; i < 20; i++) {
        TimeNow += 50000;
        CC->QuicCongestionControlOnDataSent(CC, 1200);
        QUIC_ACK_EVENT Ack = MakeBbrAckEvent(TimeNow, 200 + i, 210 + i, 1200);
        CC->QuicCongestionControlOnDataAcknowledged(CC, &Ack);
        if (Bbr->BbrState == (uint32_t)BBR_STATE_PROBE_BW) break;
    }

    ASSERT_EQ(Bbr->BbrState, (uint32_t)BBR_STATE_PROBE_BW);

    uint32_t Allowance = CC->QuicCongestionControlGetSendAllowance(CC, 10000, TRUE);
    uint32_t CW = CC->QuicCongestionControlGetCongestionWindow(CC);
    ASSERT_EQ(Allowance, CW >> 2);
}

TEST_F(BbrTest_DeepTest, Initialize_DefaultState)
{
    InitializeWithDefaults();
    const uint16_t DatagramPayloadLength =
        QuicPathGetDatagramPayloadSize(&Connection.Paths.Paths[0]);

    ASSERT_STREQ(CC->Name, "BBR");
    EXPECT_EQ(Bbr->BbrState, (uint32_t)BBR_STATE_STARTUP);
    EXPECT_EQ(Bbr->RecoveryState, (uint32_t)RECOVERY_STATE_NOT_RECOVERY);
    EXPECT_EQ(Bbr->CongestionWindow, (uint32_t)(10 * DatagramPayloadLength));
    EXPECT_EQ(Bbr->InitialCongestionWindow, (uint32_t)(10 * DatagramPayloadLength));
    EXPECT_EQ(Bbr->BytesInFlight, 0u);
    EXPECT_EQ(Bbr->Exemptions, 0u);
    EXPECT_EQ(Bbr->RoundTripCounter, 0u);
    EXPECT_FALSE(Bbr->BtlbwFound);
    EXPECT_FALSE(Bbr->ExitingQuiescence);
    EXPECT_FALSE(Bbr->EndOfRecoveryValid);
    EXPECT_FALSE(Bbr->EndOfRoundTripValid);
    EXPECT_FALSE(Bbr->AckAggregationStartTimeValid);
    EXPECT_FALSE(Bbr->ProbeRttRoundValid);
    EXPECT_FALSE(Bbr->ProbeRttEndTimeValid);
    EXPECT_TRUE(Bbr->RttSampleExpired);
    EXPECT_FALSE(Bbr->MinRttTimestampValid);
    EXPECT_EQ(Bbr->MinRtt, UINT64_MAX);
    EXPECT_FALSE(Bbr->BandwidthFilter.AppLimited);
}







TEST_F(BbrTest_DeepTest, Reset_FullReset)
{
    InitializeWithDefaults();

    CC->QuicCongestionControlOnDataSent(CC, 5000);
    ASSERT_EQ(Bbr->BytesInFlight, 5000u);

    CC->QuicCongestionControlReset(CC, TRUE);

    ASSERT_EQ(Bbr->BytesInFlight, 0u);
    ASSERT_EQ(Bbr->BbrState, (uint32_t)BBR_STATE_STARTUP);
    ASSERT_EQ(Bbr->RecoveryState, (uint32_t)RECOVERY_STATE_NOT_RECOVERY);
    ASSERT_EQ(Bbr->MinRtt, UINT64_MAX);
    ASSERT_EQ(Bbr->RoundTripCounter, 0u);
    ASSERT_FALSE(Bbr->BtlbwFound);
    ASSERT_EQ(BbrCongestionControlGetBandwidth(CC), (uint64_t)0);
}







TEST_F(BbrTest_DeepTest, Reset_PartialReset)
{
    InitializeWithDefaults();

    CC->QuicCongestionControlOnDataSent(CC, 5000);
    uint32_t BifBefore = Bbr->BytesInFlight;
    ASSERT_EQ(BifBefore, 5000u);

    CC->QuicCongestionControlReset(CC, FALSE);

    ASSERT_EQ(Bbr->BytesInFlight, BifBefore);
    ASSERT_EQ(Bbr->BbrState, (uint32_t)BBR_STATE_STARTUP);
}






TEST_F(BbrTest_DeepTest, OnDataSent_Basic)
{
    InitializeWithDefaults();
    ASSERT_EQ(Bbr->BytesInFlight, 0u);

    CC->QuicCongestionControlOnDataSent(CC, 1200);
    ASSERT_EQ(Bbr->BytesInFlight, 1200u);
}







TEST_F(BbrTest_DeepTest, OnDataSent_QuiescenceExit)
{
    InitializeWithDefaults();
    CC->QuicCongestionControlSetAppLimited(CC);

    CC->QuicCongestionControlOnDataSent(CC, 1200);
    ASSERT_TRUE(Bbr->ExitingQuiescence);
}






TEST_F(BbrTest_DeepTest, OnDataInvalidated_Basic)
{
    InitializeWithDefaults();

    CC->QuicCongestionControlOnDataSent(CC, 5000);
    ASSERT_EQ(Bbr->BytesInFlight, 5000u);

    CC->QuicCongestionControlOnDataInvalidated(CC, 2000);
    ASSERT_EQ(Bbr->BytesInFlight, 3000u);
}







TEST_F(BbrTest_DeepTest, OnDataAcknowledged_Implicit)
{
    InitializeWithDefaults();

    CC->QuicCongestionControlOnDataSent(CC, 5000);
    uint32_t CwBefore = Bbr->CongestionWindow;

    QUIC_ACK_EVENT Ack = MakeBbrAckEvent(1050000, 5, 10, 1200);
    Ack.IsImplicit = TRUE;

    CC->QuicCongestionControlOnDataAcknowledged(CC, &Ack);


    ASSERT_EQ(Bbr->BytesInFlight, 5000u);
    ASSERT_EQ(Bbr->CongestionWindow, CwBefore + 1200u);
}








TEST_F(BbrTest_DeepTest, OnDataAcknowledged_ImplicitWithNetStats)
{
    InitializeWithDefaults(10, 1280, false, true);

    CC->QuicCongestionControlOnDataSent(CC, 5000);

    QUIC_ACK_EVENT Ack = MakeBbrAckEvent(1050000, 5, 10, 1200);
    Ack.IsImplicit = TRUE;

    CC->QuicCongestionControlOnDataAcknowledged(CC, &Ack);

    ASSERT_TRUE(NetStatsCallbackInvoked);
    ASSERT_EQ(LastNetStats.BytesInFlight, 5000u);
    ASSERT_EQ(LastNetStats.CongestionWindow, CC->QuicCongestionControlGetCongestionWindow(CC));
}







TEST_F(BbrTest_DeepTest, OnDataAcknowledged_WithNetStats)
{
    InitializeWithDefaults(10, 1280, false, true);

    CC->QuicCongestionControlOnDataSent(CC, 5000);

    QUIC_ACK_EVENT Ack = MakeBbrAckEvent(1050000, 5, 10, 1200);
    CC->QuicCongestionControlOnDataAcknowledged(CC, &Ack);

    ASSERT_EQ(Bbr->BytesInFlight, 5000u - 1200u);
    ASSERT_TRUE(NetStatsCallbackInvoked);
    ASSERT_EQ(LastNetStats.BytesInFlight, 5000u - 1200u);
    ASSERT_EQ(LastNetStats.CongestionWindow, CC->QuicCongestionControlGetCongestionWindow(CC));
    ASSERT_EQ(LastNetStats.Bandwidth, BbrCongestionControlGetBandwidth(CC) / 8);
}








TEST_F(BbrTest_DeepTest, OnDataAcknowledged_AppLimitedPacket)
{
    InitializeWithDefaults();

    CC->QuicCongestionControlOnDataSent(CC, 5000);


    CC->QuicCongestionControlSetAppLimited(CC);
    ASSERT_TRUE(CC->QuicCongestionControlIsAppLimited(CC));



    QUIC_ACK_EVENT Ack = MakeBbrAckEvent(1050000, 0, 10, 1200);
    Ack.AckedPackets = NULL;
    Ack.IsLargestAckedPacketAppLimited = TRUE;

    CC->QuicCongestionControlOnDataAcknowledged(CC, &Ack);

    ASSERT_EQ(Bbr->BytesInFlight, 5000u - 1200u);

    ASSERT_TRUE(CC->QuicCongestionControlIsAppLimited(CC));
}






TEST_F(BbrTest_DeepTest, UpdateCongestionWindow_StartupGrowth)
{
    InitializeWithDefaults();
    uint32_t InitialCW = Bbr->CongestionWindow;

    CC->QuicCongestionControlOnDataSent(CC, 5000);
    QUIC_ACK_EVENT Ack = MakeBbrAckEvent(1050000, 5, 10, 1200);
    CC->QuicCongestionControlOnDataAcknowledged(CC, &Ack);


    ASSERT_EQ(Bbr->CongestionWindow, InitialCW + 1200u);
}







TEST_F(BbrTest_DeepTest, UpdateCongestionWindow_ProbeRttNoUpdate)
{
    InitializeWithDefaults();
    uint64_t ExpiredTime = DriveToProbeRtt();
    ASSERT_EQ(Bbr->BbrState, (uint32_t)BBR_STATE_PROBE_RTT);

    uint32_t CwBefore = Bbr->CongestionWindow;
    CC->QuicCongestionControlOnDataSent(CC, 100);
    QUIC_ACK_EVENT Ack3 = MakeBbrAckEvent(ExpiredTime + 1000, 5, 6, 100);
    Ack3.IsImplicit = FALSE;
    CC->QuicCongestionControlOnDataAcknowledged(CC, &Ack3);

    ASSERT_EQ(Bbr->CongestionWindow, CwBefore);
}








TEST_F(BbrTest_DeepTest, UpdateCongestionWindow_AckHeightFilterEntry)
{
    InitializeWithDefaults();

    uint64_t TimeNow = DriveToBtlbwFound();














    TimeNow += 1000;
    CC->QuicCongestionControlOnDataSent(CC, 5000);

    QUIC_ACK_EVENT Ack = MakeBbrAckEvent(TimeNow, 500, 510, 5000, 50000, 45000, TRUE);
    CC->QuicCongestionControlOnDataAcknowledged(CC, &Ack);





    uint32_t PrevCW = Bbr->CongestionWindow - 5000;
    uint32_t Expected = PrevCW + 5000;
    ASSERT_EQ(Bbr->CongestionWindow, Expected);
}







TEST_F(BbrTest_DeepTest, UpdateAckAggregation_FirstCall)
{
    InitializeWithDefaults();
    ASSERT_FALSE(Bbr->AckAggregationStartTimeValid);

    CC->QuicCongestionControlOnDataSent(CC, 5000);
    QUIC_ACK_EVENT Ack = MakeBbrAckEvent(1050000, 5, 10, 1200);
    CC->QuicCongestionControlOnDataAcknowledged(CC, &Ack);

    ASSERT_TRUE(Bbr->AckAggregationStartTimeValid);


    ASSERT_EQ(Bbr->AckAggregationStartTime, 1050000u);
    ASSERT_EQ(Bbr->AggregatedAckBytes, 0u);
}








TEST_F(BbrTest_DeepTest, SetSendQuantum_MediumPacingRate)
{
    InitializeWithDefaults();







    auto PacketBuf = MakeBbrPacket(
        1200, TRUE, FALSE,
        20000, 1000000,
        10000, 984000,
        5000, 1034000, 1034000);
    auto& Packet = PacketBuf.Metadata;

    CC->QuicCongestionControlOnDataSent(CC, 1200);

    QUIC_ACK_EVENT Ack = MakeBbrAckEvent(1050000, 5, 10, 1200, 50000, 45000, TRUE);
    Ack.AckedPackets = &Packet;
    Ack.AdjustedAckTime = 1050000;
    Ack.NumTotalAckedRetransmittableBytes = 15000;
    CC->QuicCongestionControlOnDataAcknowledged(CC, &Ack);







    const uint16_t DPL = QuicPathGetDatagramPayloadSize(&Connection.Paths.Paths[0]);
    ASSERT_EQ(Bbr->SendQuantum, (uint64_t)(DPL * 2));
}








TEST_F(BbrTest_DeepTest, SetSendQuantum_HighPacingRate)
{
    InitializeWithDefaults();







    auto PacketBuf = MakeBbrPacket(
        1200, TRUE, FALSE,
        20000, 1000000,
        10000, 999200,
        5000, 1049200, 1049200);
    auto& Packet = PacketBuf.Metadata;

    CC->QuicCongestionControlOnDataSent(CC, 1200);

    QUIC_ACK_EVENT Ack = MakeBbrAckEvent(1050000, 5, 10, 1200, 50000, 45000, TRUE);
    Ack.AckedPackets = &Packet;
    Ack.AdjustedAckTime = 1050000;
    Ack.NumTotalAckedRetransmittableBytes = 15000;
    CC->QuicCongestionControlOnDataAcknowledged(CC, &Ack);







    ASSERT_EQ(Bbr->SendQuantum, (uint64_t)65536);
}








TEST_F(BbrTest_DeepTest, BandwidthFilter_WithLastAckedInfo)
{
    InitializeWithDefaults();

    auto PacketBuf = MakeBbrPacket(
        1200, TRUE, FALSE,
        15000, 1000000,
        10000, 900000,
        8000, 950000, 950000);
    auto& Packet = PacketBuf.Metadata;

    CC->QuicCongestionControlOnDataSent(CC, 1200);

    QUIC_ACK_EVENT Ack = MakeBbrAckEvent(1050000, 5, 10, 1200);
    Ack.AckedPackets = &Packet;
    Ack.NumTotalAckedRetransmittableBytes = 12000;
    CC->QuicCongestionControlOnDataAcknowledged(CC, &Ack);

    ASSERT_EQ(BbrCongestionControlGetBandwidth(CC), (uint64_t)320000);
}







TEST_F(BbrTest_DeepTest, BandwidthFilter_NoLastAckedInfo)
{
    InitializeWithDefaults();

    auto PacketBuf = MakeBbrPacket(1200, FALSE, FALSE, 0, 900000);
    auto& Packet = PacketBuf.Metadata;

    CC->QuicCongestionControlOnDataSent(CC, 1200);

    QUIC_ACK_EVENT Ack = MakeBbrAckEvent(1050000, 5, 10, 1200);
    Ack.AckedPackets = &Packet;
    CC->QuicCongestionControlOnDataAcknowledged(CC, &Ack);

    ASSERT_EQ(BbrCongestionControlGetBandwidth(CC), (uint64_t)64000);
}








TEST_F(BbrTest_DeepTest, BandwidthFilter_ZeroSendElapsed)
{
    InitializeWithDefaults();

    auto PacketBuf = MakeBbrPacket(
        1200, TRUE, FALSE,
        15000, 1000000,
        10000, 1000000,
        8000, 950000, 950000);
    auto& Packet = PacketBuf.Metadata;


    CC->QuicCongestionControlOnDataSent(CC, 1200);

    QUIC_ACK_EVENT Ack = MakeBbrAckEvent(1050000, 5, 10, 1200);
    Ack.AckedPackets = &Packet;
    Ack.NumTotalAckedRetransmittableBytes = 12000;
    CC->QuicCongestionControlOnDataAcknowledged(CC, &Ack);

    ASSERT_EQ(BbrCongestionControlGetBandwidth(CC), (uint64_t)320000);
}








TEST_F(BbrTest_DeepTest, BandwidthFilter_AckElapsedSecondBranch)
{
    InitializeWithDefaults();

    auto PacketBuf = MakeBbrPacket(
        1200, TRUE, FALSE,
        15000, 1000000,
        10000, 900000,
        8000, 1100000, 900000);
    auto& Packet = PacketBuf.Metadata;

    CC->QuicCongestionControlOnDataSent(CC, 1200);

    QUIC_ACK_EVENT Ack = MakeBbrAckEvent(1050000, 5, 10, 1200);
    Ack.AckedPackets = &Packet;
    Ack.AdjustedAckTime = 1050000;
    Ack.NumTotalAckedRetransmittableBytes = 12000;
    CC->QuicCongestionControlOnDataAcknowledged(CC, &Ack);

    ASSERT_EQ(BbrCongestionControlGetBandwidth(CC), (uint64_t)213333);
}









TEST_F(BbrTest_DeepTest, BandwidthFilter_ZeroAckElapsed)
{
    InitializeWithDefaults();

    auto PacketBuf = MakeBbrPacket(
        1200, TRUE, FALSE,
        15000, 1000000,
        10000, 900000,
        8000, 1050000, 1050000);
    auto& Packet = PacketBuf.Metadata;


    CC->QuicCongestionControlOnDataSent(CC, 1200);

    QUIC_ACK_EVENT Ack = MakeBbrAckEvent(1050000, 5, 10, 1200);
    Ack.AckedPackets = &Packet;
    Ack.AdjustedAckTime = 1050000;
    Ack.NumTotalAckedRetransmittableBytes = 12000;
    CC->QuicCongestionControlOnDataAcknowledged(CC, &Ack);

    ASSERT_EQ(BbrCongestionControlGetBandwidth(CC), (uint64_t)400000);
}







TEST_F(BbrTest_DeepTest, BandwidthFilter_ZeroLengthSkipped)
{
    InitializeWithDefaults();

    auto PacketBuf = MakeBbrPacket(0, FALSE, FALSE, 0, 0);
    auto& Packet = PacketBuf.Metadata;

    CC->QuicCongestionControlOnDataSent(CC, 1200);

    QUIC_ACK_EVENT Ack = MakeBbrAckEvent(1050000, 5, 10, 1200);
    Ack.AckedPackets = &Packet;
    CC->QuicCongestionControlOnDataAcknowledged(CC, &Ack);

    ASSERT_EQ(BbrCongestionControlGetBandwidth(CC), (uint64_t)0);
}







TEST_F(BbrTest_DeepTest, BandwidthFilter_BothRatesMaxSkip)
{
    InitializeWithDefaults();

    auto PacketBuf = MakeBbrPacket(1200, FALSE, FALSE, 0, 1050000);
    auto& Packet = PacketBuf.Metadata;


    CC->QuicCongestionControlOnDataSent(CC, 1200);

    QUIC_ACK_EVENT Ack = MakeBbrAckEvent(1050000, 5, 10, 1200);
    Ack.AckedPackets = &Packet;
    CC->QuicCongestionControlOnDataAcknowledged(CC, &Ack);

    ASSERT_EQ(BbrCongestionControlGetBandwidth(CC), (uint64_t)0);
}








TEST_F(BbrTest_DeepTest, BandwidthFilter_AppLimitedExit)
{
    InitializeWithDefaults();

    CC->QuicCongestionControlSetAppLimited(CC);

    auto PacketBuf = MakeBbrPacket(1200, FALSE, FALSE, 0, 900000);
    auto& Packet = PacketBuf.Metadata;

    CC->QuicCongestionControlOnDataSent(CC, 1200);


    QUIC_ACK_EVENT Ack = MakeBbrAckEvent(1050000, 100, 110, 1200);
    Ack.AckedPackets = &Packet;
    CC->QuicCongestionControlOnDataAcknowledged(CC, &Ack);

    ASSERT_FALSE(CC->QuicCongestionControlIsAppLimited(CC));
}









TEST_F(BbrTest_DeepTest, BandwidthFilter_AppLimitedNoUpdate)
{
    InitializeWithDefaults();


    PumpBandwidthSample(1050000, 1, 1200, 10000000, 45000);

    uint64_t BwBefore = BbrCongestionControlGetBandwidth(CC);


    auto PacketBuf = MakeBbrPacket(1200, FALSE, TRUE, 0, 1000000);
    auto& Packet = PacketBuf.Metadata;

    CC->QuicCongestionControlOnDataSent(CC, 1200);

    QUIC_ACK_EVENT Ack = MakeBbrAckEvent(1200000, 10, 15, 1200);
    Ack.AckedPackets = &Packet;
    Ack.IsLargestAckedPacketAppLimited = TRUE;
    CC->QuicCongestionControlOnDataAcknowledged(CC, &Ack);


    ASSERT_EQ(BbrCongestionControlGetBandwidth(CC), BwBefore);
}








TEST_F(BbrTest_DeepTest, BandwidthFilter_MultiplePackets)
{
    InitializeWithDefaults();

    auto Packet1Buf = MakeBbrPacket(
        1200, TRUE, FALSE,
        15000, 1000000,
        10000, 900000,
        8000, 950000, 950000);
    auto& Packet1 = Packet1Buf.Metadata;

    auto Packet2Buf = MakeBbrPacket(
        600, TRUE, FALSE,
        16200, 1010000,
        12000, 950000,
        10000, 980000, 980000);
    auto& Packet2 = Packet2Buf.Metadata;

    Packet1.Next = &Packet2;

    CC->QuicCongestionControlOnDataSent(CC, 1800);

    QUIC_ACK_EVENT Ack = MakeBbrAckEvent(1050000, 5, 10, 1800);
    Ack.AckedPackets = &Packet1;
    Ack.NumTotalAckedRetransmittableBytes = 14000;
    CC->QuicCongestionControlOnDataAcknowledged(CC, &Ack);







    uint64_t BytesDelivered = 14000 - 10000;
    uint64_t AckElapsed = 1050000 - 980000;
    uint64_t ExpectedBW = BytesDelivered * 8 * 1000000 / AckElapsed;
    ASSERT_EQ(BbrCongestionControlGetBandwidth(CC), ExpectedBW);
}








TEST_F(BbrTest_DeepTest, ProbeBw_DrainGainAdvancesCycle)
{
    InitializeWithDefaults();

    uint64_t TimeNow = DriveToBtlbwFound();
    ASSERT_EQ(Bbr->BbrState, (uint32_t)BBR_STATE_PROBE_BW);








    uint64_t LargestAck = 300;
    uint64_t LargestSent = 310;
    for (int i = 0; i < 8; i++) {
        TimeNow += Bbr->MinRtt + 1000;
        CC->QuicCongestionControlOnDataSent(CC, 1200);
        QUIC_ACK_EVENT Ack = MakeBbrAckEvent(TimeNow, LargestAck, LargestSent, 1200, 50000, 45000, TRUE);
        Ack.HasLoss = TRUE;
        CC->QuicCongestionControlOnDataAcknowledged(CC, &Ack);
        LargestAck += 10;
        LargestSent += 10;
        if (Bbr->PacingCycleIndex == 1) break;
    }

    ASSERT_EQ(Bbr->PacingCycleIndex, (uint8_t)1);
    ASSERT_EQ(Bbr->PacingGain, (uint32_t)192);




    TimeNow += Bbr->MinRtt + 1000;
    CC->QuicCongestionControlOnDataSent(CC, 100);
    QUIC_ACK_EVENT DrainAck = MakeBbrAckEvent(TimeNow, LargestAck, LargestSent + 10, 100, 50000, 45000, TRUE);
    CC->QuicCongestionControlOnDataAcknowledged(CC, &DrainAck);


    ASSERT_EQ(Bbr->PacingCycleIndex, (uint8_t)2);
}









TEST_F(BbrTest_DeepTest, ProbeBw_HighGainSuppressesCycleAdvance)
{
    InitializeWithDefaults();

    uint64_t TimeNow = DriveToBtlbwFound();
    ASSERT_EQ(Bbr->BbrState, (uint32_t)BBR_STATE_PROBE_BW);



    uint64_t LargestAck = 300;
    uint64_t LargestSent = 310;
    for (int i = 0; i < 8; i++) {
        if (Bbr->PacingCycleIndex == 0) break;
        TimeNow += Bbr->MinRtt + 1000;
        CC->QuicCongestionControlOnDataSent(CC, 1200);
        QUIC_ACK_EVENT Ack = MakeBbrAckEvent(TimeNow, LargestAck, LargestSent, 1200, 50000, 45000, TRUE);
        Ack.HasLoss = TRUE;
        CC->QuicCongestionControlOnDataAcknowledged(CC, &Ack);
        LargestAck += 10;
        LargestSent += 10;
    }

    ASSERT_EQ(Bbr->PacingCycleIndex, (uint8_t)0);
    ASSERT_EQ(Bbr->PacingGain, (uint32_t)320);






    TimeNow += Bbr->MinRtt + 1000;
    CC->QuicCongestionControlOnDataSent(CC, 100);
    QUIC_ACK_EVENT HighGainAck = MakeBbrAckEvent(TimeNow, LargestAck, LargestSent + 10, 100, 50000, 45000, TRUE);
    HighGainAck.HasLoss = FALSE;
    CC->QuicCongestionControlOnDataAcknowledged(CC, &HighGainAck);


    ASSERT_EQ(Bbr->PacingCycleIndex, (uint8_t)0);
}










TEST_F(BbrTest_DeepTest, ProbeBw_CycleWaitsForMinRtt)
{
    InitializeWithDefaults();

    uint64_t TimeNow = DriveToBtlbwFound();
    ASSERT_EQ(Bbr->BbrState, (uint32_t)BBR_STATE_PROBE_BW);




    uint64_t LargestAck = 300;
    uint64_t LargestSent = 310;
    while (Bbr->PacingCycleIndex < 2 || Bbr->PacingCycleIndex > 6) {
        TimeNow += Bbr->MinRtt + 1000;
        CC->QuicCongestionControlOnDataSent(CC, 1200);
        QUIC_ACK_EVENT Ack = MakeBbrAckEvent(TimeNow, LargestAck, LargestSent, 1200, 50000, 45000, TRUE);
        Ack.HasLoss = TRUE;
        CC->QuicCongestionControlOnDataAcknowledged(CC, &Ack);
        LargestAck += 10;
        LargestSent += 10;
    }

    ASSERT_GE(Bbr->PacingCycleIndex, (uint32_t)2);
    ASSERT_LE(Bbr->PacingCycleIndex, (uint32_t)6);
    ASSERT_EQ(Bbr->PacingGain, (uint32_t)256);

    const uint32_t CycleIndexBefore = Bbr->PacingCycleIndex;
    const uint64_t CycleStartBefore = Bbr->CycleStart;
    const uint64_t MinRtt = Bbr->MinRtt;
    ASSERT_GT(MinRtt, (uint64_t)0);


    TimeNow += MinRtt / 2;
    CC->QuicCongestionControlOnDataSent(CC, 1200);
    QUIC_ACK_EVENT EarlyAck = MakeBbrAckEvent(TimeNow, LargestAck, LargestSent, 1200, 50000, 45000, TRUE);
    EarlyAck.HasLoss = FALSE;
    CC->QuicCongestionControlOnDataAcknowledged(CC, &EarlyAck);

    ASSERT_EQ(Bbr->PacingCycleIndex, CycleIndexBefore);
    ASSERT_EQ(Bbr->PacingGain, (uint32_t)256);
    ASSERT_EQ(Bbr->CycleStart, CycleStartBefore);


    TimeNow += MinRtt / 2 + 1000;
    LargestAck += 10;
    LargestSent += 10;
    CC->QuicCongestionControlOnDataSent(CC, 1200);
    QUIC_ACK_EVENT LateAck = MakeBbrAckEvent(TimeNow, LargestAck, LargestSent, 1200, 50000, 45000, TRUE);
    LateAck.HasLoss = FALSE;
    CC->QuicCongestionControlOnDataAcknowledged(CC, &LateAck);

    ASSERT_EQ(Bbr->PacingCycleIndex, (CycleIndexBefore + 1) % 8);
    ASSERT_EQ(Bbr->PacingGain, (uint32_t)256);
}






TEST_F(BbrTest_DeepTest, SetExemption_Zero)
{
    InitializeWithDefaults();
    CC->QuicCongestionControlSetExemption(CC, 5);
    ASSERT_EQ(CC->QuicCongestionControlGetExemptions(CC), 5u);

    CC->QuicCongestionControlSetExemption(CC, 0);
    ASSERT_EQ(CC->QuicCongestionControlGetExemptions(CC), 0u);
}

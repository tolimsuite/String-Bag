#include "main.h"
#ifdef QUIC_CLOG
#include "CubicTest.cpp.clog.h"
#endif

extern "C" uint32_t CubeRoot(uint32_t Radicand);







struct CubeRootTestParam {
    uint32_t Input;
    uint32_t Expected;
};

class CubeRootTest : public ::testing::TestWithParam<CubeRootTestParam> {};

TEST_P(CubeRootTest, ReturnsExpectedValue)
{
    auto param = GetParam();
    ASSERT_EQ(CubeRoot(param.Input), param.Expected);
}

INSTANTIATE_TEST_SUITE_P(
    CubeRootCases,
    CubeRootTest,
    ::testing::Values(

        CubeRootTestParam{0, 0},
        CubeRootTestParam{1, 1},
        CubeRootTestParam{UINT32_MAX, 1625},

        CubeRootTestParam{8, 2},
        CubeRootTestParam{27, 3},
        CubeRootTestParam{64, 4},
        CubeRootTestParam{125, 5},
        CubeRootTestParam{1000, 10},
        CubeRootTestParam{4096, 16},

        CubeRootTestParam{2, 1},
        CubeRootTestParam{7, 1},
        CubeRootTestParam{9, 2},
        CubeRootTestParam{26, 2},
        CubeRootTestParam{100, 4},

        CubeRootTestParam{1000000, 100},
        CubeRootTestParam{1000000000, 1000}
    ));






static void InitializeMockConnection(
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
    Connection.Paths.Paths[0].GotFirstRttSample = FALSE;
    Connection.Paths.Paths[0].SmoothedRtt = 0;
}






static QUIC_ACK_EVENT MakeAckEvent(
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




static QUIC_LOSS_EVENT MakeLossEvent(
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






class CubicTest : public ::testing::Test {
protected:
    static constexpr uint16_t kIPv6UdpOverhead = 48;



    static constexpr uint64_t kHyStartBaselineRtt = 40000;
    static constexpr uint64_t kHyStartRttAboveThreshold = 46000;
    static constexpr uint64_t kHyStartRttBelowThreshold = 42000;
    static constexpr uint64_t kHyStartRttDecrease = 38000;

    QUIC_CONNECTION Connection{};
    QUIC_SETTINGS_INTERNAL Settings{};
    QUIC_CONGESTION_CONTROL_CUBIC* Cubic;
    QUIC_CONGESTION_CONTROL* CC;





    void InitializeWithDefaults(
        uint32_t WindowPackets = 10,
        bool HyStart = false,
        uint16_t Mtu = 1280,
        uint32_t IdleTimeoutMs = 1000,
        bool GotRttSample = false,
        uint64_t SmoothedRtt = 50000,
        bool SetMinRtt = false,
        uint64_t MinRtt = 40000,
        uint64_t RttVariance = 5000
    )
    {
        Settings.InitialWindowPackets = WindowPackets;
        Settings.SendIdleTimeoutMs = IdleTimeoutMs;
        Settings.HyStartEnabled = HyStart ? TRUE : FALSE;

        InitializeMockConnection(Connection, Mtu);
        Connection.Settings.HyStartEnabled = HyStart ? TRUE : FALSE;
        if (GotRttSample) {
            Connection.Paths.Paths[0].GotFirstRttSample = TRUE;
            Connection.Paths.Paths[0].SmoothedRtt = SmoothedRtt;
        }
        if (SetMinRtt) {
            Connection.Paths.Paths[0].MinRtt = MinRtt;
            Connection.Paths.Paths[0].RttVariance = RttVariance;
        }
        CC = &Connection.CongestionControl;
        CubicCongestionControlInitialize(CC, &Settings);
        Cubic = &CC->Cubic;
    }

    void InitializeDefaultWithRtt(uint32_t WindowPackets = 10, bool HyStart = true) {
        InitializeWithDefaults( WindowPackets, HyStart, 1280, 1000, true, 50000);
    }











    uint32_t EnterCongestionAvoidance(uint32_t LostBytes = 2400) {
        CC->QuicCongestionControlOnDataSent(CC, Cubic->CongestionWindow);
        Connection.Send.NextPacketNumber = 10;

        QUIC_LOSS_EVENT LossEvent = MakeLossEvent(LostBytes, 5, 10);
        CC->QuicCongestionControlOnDataLost(CC, &LossEvent);

        Connection.Send.NextPacketNumber = 15;
        CC->QuicCongestionControlOnDataSent(CC, 5000);

        QUIC_ACK_EVENT ExitAck = MakeAckEvent(1050000, 11, 20, 1200);
        CC->QuicCongestionControlOnDataAcknowledged(CC, &ExitAck);

        return Cubic->CongestionWindow;
    }



















    void EnterHyStartActive() {
        Connection.Send.NextPacketNumber = 100;
        Cubic->HyStartRoundEnd = 100;
        Cubic->MinRttInLastRound = kHyStartBaselineRtt;

        for (uint32_t i = 0; i < QUIC_HYSTART_DEFAULT_N_SAMPLING; i++) {
            CC->QuicCongestionControlOnDataSent(CC, 1200);
            QUIC_ACK_EVENT AckEvent = MakeAckEvent(
                1000000 + (i * 10000), 10 + i, 15 + i, 1200,
                50000, kHyStartRttAboveThreshold);
            CC->QuicCongestionControlOnDataAcknowledged(CC, &AckEvent);
        }

        CC->QuicCongestionControlOnDataSent(CC, 1200);
        QUIC_ACK_EVENT TriggerAck = MakeAckEvent(1100000, 20, 25, 1200, 50000, kHyStartRttAboveThreshold + 1000);
        CC->QuicCongestionControlOnDataAcknowledged(CC, &TriggerAck);
    }
};
























TEST_F(CubicTest, OnDataAcknowledged_BasicAck)
{
    InitializeDefaultWithRtt(  10,  false);

    uint32_t InitialWindow = Cubic->CongestionWindow;




    uint32_t BytesSent = 10000;
    CC->QuicCongestionControlOnDataSent(CC, BytesSent);

    uint32_t BytesAcked = 5000;
    QUIC_ACK_EVENT AckEvent = MakeAckEvent(1050000, 5, 10, BytesAcked);

    CC->QuicCongestionControlOnDataAcknowledged(CC, &AckEvent);



    ASSERT_EQ(Cubic->CongestionWindow, InitialWindow + BytesAcked);
    ASSERT_EQ(Cubic->BytesInFlight, BytesSent - BytesAcked);
}







TEST_F(CubicTest, OnDataLost_WindowReduction)
{
    InitializeDefaultWithRtt(  20,  true);
    uint32_t InitialWindow = Cubic->CongestionWindow;


    CC->QuicCongestionControlOnDataSent(CC, 10000);

    QUIC_LOSS_EVENT LossEvent = MakeLossEvent(3600, 10, 15);

    CC->QuicCongestionControlOnDataLost(CC, &LossEvent);





    uint32_t ExpectedWindow = InitialWindow * 7 / 10;
    ASSERT_EQ(Cubic->CongestionWindow, ExpectedWindow);
    ASSERT_EQ(Cubic->SlowStartThreshold, ExpectedWindow);


    ASSERT_TRUE(Cubic->IsInRecovery);
    ASSERT_TRUE(Cubic->HasHadCongestionEvent);
}








TEST_F(CubicTest, OnEcn_CongestionSignal)
{
    InitializeDefaultWithRtt(  20,  true);
    uint32_t InitialWindow = Cubic->CongestionWindow;


    CC->QuicCongestionControlOnDataSent(CC, 10000);

    QUIC_ECN_EVENT EcnEvent{};
    EcnEvent.LargestPacketNumberAcked = 10;
    EcnEvent.LargestSentPacketNumber = 15;

    CC->QuicCongestionControlOnEcn(CC, &EcnEvent);




    uint32_t ExpectedWindow = InitialWindow * 7 / 10;
    ASSERT_EQ(Cubic->CongestionWindow, ExpectedWindow);


    ASSERT_TRUE(Cubic->IsInRecovery);
    ASSERT_TRUE(Cubic->HasHadCongestionEvent);
}







TEST_F(CubicTest, FastConvergence_AdditionalReduction)
{
    InitializeDefaultWithRtt(  30,  true);



    uint32_t InitialWindow = Cubic->CongestionWindow;
    CC->QuicCongestionControlOnDataSent(CC, InitialWindow);


    QUIC_LOSS_EVENT FirstLoss = MakeLossEvent(3000, 5, 10);

    CC->QuicCongestionControlOnDataLost(CC, &FirstLoss);



    QUIC_ACK_EVENT AckEvent = MakeAckEvent(1000000, 10, 15, 5000);

    CC->QuicCongestionControlOnDataAcknowledged(CC, &AckEvent);


    CC->QuicCongestionControlOnDataSent(CC, 3000);



    QUIC_LOSS_EVENT LossEvent = MakeLossEvent(3000, 15, 20);

    CC->QuicCongestionControlOnDataLost(CC, &LossEvent);





    uint32_t WindowAfterFirstLoss = InitialWindow * 7 / 10;
    uint32_t ExpectedWindowMax = WindowAfterFirstLoss * 17 / 20;
    ASSERT_EQ(Cubic->WindowMax, ExpectedWindowMax);
}







TEST_F(CubicTest, Recovery_ExitOnNewAck)
{
    InitializeDefaultWithRtt(  20,   true);


    CC->QuicCongestionControlOnDataSent(CC, 5000);
    Connection.Send.NextPacketNumber = 10;

    QUIC_LOSS_EVENT LossEvent = MakeLossEvent(1200, 8, 10);

    CC->QuicCongestionControlOnDataLost(CC, &LossEvent);


    ASSERT_TRUE(Cubic->IsInRecovery);
    ASSERT_FALSE(Cubic->IsInPersistentCongestion);


    Connection.Send.NextPacketNumber = 15;

    QUIC_ACK_EVENT AckEvent = MakeAckEvent(1000000, 15, 20, 1200);

    CC->QuicCongestionControlOnDataAcknowledged(CC, &AckEvent);


    ASSERT_FALSE(Cubic->IsInRecovery);
    ASSERT_FALSE(Cubic->IsInPersistentCongestion);
}







TEST_F(CubicTest, Recovery_StayOnOldAck)
{
    InitializeDefaultWithRtt(  20,  false);

    CC->QuicCongestionControlOnDataSent(CC, 5000);
    Connection.Send.NextPacketNumber = 10;


    QUIC_LOSS_EVENT LossEvent = MakeLossEvent(1200, 5, 10);
    CC->QuicCongestionControlOnDataLost(CC, &LossEvent);

    ASSERT_TRUE(Cubic->IsInRecovery);
    uint32_t WindowInRecovery = Cubic->CongestionWindow;


    QUIC_ACK_EVENT StayAck = MakeAckEvent(1050000, 10, 15, 1200);
    CC->QuicCongestionControlOnDataAcknowledged(CC, &StayAck);

    ASSERT_TRUE(Cubic->IsInRecovery);

    ASSERT_EQ(Cubic->CongestionWindow, WindowInRecovery);


    QUIC_ACK_EVENT OlderAck = MakeAckEvent(1060000, 8, 15, 600);
    CC->QuicCongestionControlOnDataAcknowledged(CC, &OlderAck);

    ASSERT_TRUE(Cubic->IsInRecovery);
    ASSERT_EQ(Cubic->CongestionWindow, WindowInRecovery);


    Connection.Send.NextPacketNumber = 20;
    QUIC_ACK_EVENT ExitAck = MakeAckEvent(1100000, 11, 25, 600);
    CC->QuicCongestionControlOnDataAcknowledged(CC, &ExitAck);

    ASSERT_FALSE(Cubic->IsInRecovery);
}








TEST_F(CubicTest, Recovery_DoubleLossNoDoubleReduction)
{
    InitializeDefaultWithRtt(  20,  false);

    CC->QuicCongestionControlOnDataSent(CC, 10000);
    Connection.Send.NextPacketNumber = 10;


    QUIC_LOSS_EVENT FirstLoss = MakeLossEvent(1200, 5, 10);
    CC->QuicCongestionControlOnDataLost(CC, &FirstLoss);

    ASSERT_TRUE(Cubic->IsInRecovery);
    uint32_t WindowAfterFirstLoss = Cubic->CongestionWindow;
    uint32_t BytesInFlightAfterFirstLoss = Cubic->BytesInFlight;



    uint32_t SecondLostBytes = 600;
    QUIC_LOSS_EVENT SecondLoss = MakeLossEvent(SecondLostBytes, 8, 10);
    CC->QuicCongestionControlOnDataLost(CC, &SecondLoss);

    ASSERT_TRUE(Cubic->IsInRecovery);
    ASSERT_EQ(Cubic->CongestionWindow, WindowAfterFirstLoss);
    ASSERT_EQ(Cubic->BytesInFlight, BytesInFlightAfterFirstLoss - SecondLostBytes);
}








TEST_F(CubicTest, MinimumWindowFloor_AfterLoss)
{
    InitializeDefaultWithRtt(  2,  false);
    const uint16_t DatagramPayloadLength = QuicPathGetDatagramPayloadSize(&Connection.Paths.Paths[0]);
    uint32_t InitialWindow = Cubic->CongestionWindow;


    ASSERT_EQ(InitialWindow, (uint32_t)DatagramPayloadLength * 2);

    CC->QuicCongestionControlOnDataSent(CC, 1200);
    Connection.Send.NextPacketNumber = 10;

    QUIC_LOSS_EVENT LossEvent = MakeLossEvent(600, 5, 10);
    CC->QuicCongestionControlOnDataLost(CC, &LossEvent);


    uint32_t MinimumWindow = DatagramPayloadLength * QUIC_PERSISTENT_CONGESTION_WINDOW_PACKETS;
    uint32_t BetaReduced = InitialWindow * 7 / 10;
    ASSERT_LT(BetaReduced, MinimumWindow);
    ASSERT_EQ(Cubic->CongestionWindow, MinimumWindow);
    ASSERT_EQ(Cubic->SlowStartThreshold, MinimumWindow);
}








TEST_F(CubicTest, SlowStart_BytesInFlightMaxClamp)
{
    InitializeDefaultWithRtt(  10,  false);
    uint32_t InitialWindow = Cubic->CongestionWindow;


    Cubic->BytesInFlightMax = 2000;


    CC->QuicCongestionControlOnDataSent(CC, 1200);

    QUIC_ACK_EVENT AckEvent = MakeAckEvent(1050000, 5, 10, 1200);
    CC->QuicCongestionControlOnDataAcknowledged(CC, &AckEvent);



    ASSERT_EQ(Cubic->CongestionWindow, 2 * 2000u);
    ASSERT_LT(Cubic->CongestionWindow, InitialWindow + 1200);
}







TEST_F(CubicTest, CongestionAvoidance_AIMDvsCubicSelection)
{
    InitializeDefaultWithRtt(  20,   true);
    const uint16_t DatagramPayloadLength = QuicPathGetDatagramPayloadSize(&Connection.Paths.Paths[0]);

    EnterCongestionAvoidance();


    CC->QuicCongestionControlOnDataSent(CC, 3000);

    QUIC_ACK_EVENT CongAvoidAck = MakeAckEvent(1100000, 15, 25, 1200);

    uint32_t WindowBeforeCongAvoid = Cubic->CongestionWindow;

    CC->QuicCongestionControlOnDataAcknowledged(CC, &CongAvoidAck);



    ASSERT_FALSE(Cubic->IsInRecovery);



    uint32_t KCubic = Cubic->KCubic;
    uint32_t WindowMax = Cubic->WindowMax;

    uint64_t TimeInCongAvoidUs = CongAvoidAck.TimeNow - Cubic->TimeOfCongAvoidStart;
    int64_t DeltaT =
        ((int64_t)TimeInCongAvoidUs -
         (int64_t)KCubic * 1000 +
         (int64_t)CongAvoidAck.SmoothedRtt) / 1000;

    int64_t CubicWindow =
        ((((DeltaT * DeltaT) >> 10) * DeltaT *
         (int64_t)(DatagramPayloadLength * 4 / 10)) >> 20) +
        (int64_t)WindowMax;


    ASSERT_GT(CubicWindow, (int64_t)Cubic->AimdWindow);

    uint64_t TargetWindow = CXPLAT_MAX(
        WindowBeforeCongAvoid,
        CXPLAT_MIN((uint64_t)CubicWindow, (uint64_t)WindowBeforeCongAvoid + (WindowBeforeCongAvoid >> 1)));
    uint32_t ExpectedGrowth =
        (uint32_t)(((TargetWindow - WindowBeforeCongAvoid) * DatagramPayloadLength) / WindowBeforeCongAvoid);

    ASSERT_GT(Cubic->CongestionWindow, WindowBeforeCongAvoid);
    ASSERT_EQ(Cubic->CongestionWindow, WindowBeforeCongAvoid + ExpectedGrowth);
}












TEST_F(CubicTest, AIMD_SequentialLinearConvergence)
{
    InitializeDefaultWithRtt(  10,  true);
    const uint16_t DatagramPayloadLength = QuicPathGetDatagramPayloadSize(&Connection.Paths.Paths[0]);

    EnterCongestionAvoidance();






    uint32_t InitialAimdWindow = 1000;
    Cubic->AimdWindow = InitialAimdWindow;
    Cubic->WindowPrior = InitialAimdWindow;
    Cubic->AimdAccumulator = 0;


    CC->QuicCongestionControlOnDataSent(CC, 20000);


    uint32_t ExpectedAimdWindow = InitialAimdWindow;
    uint32_t ExpectedAccumulator = 0;
    uint64_t TimeUs = 1100000;
    uint32_t PacketNum = 21;

    const int NumAcks = 5;
    for (int i = 0; i < NumAcks; i++) {
        uint32_t BytesAcked = ExpectedAimdWindow + DatagramPayloadLength + 100;

        QUIC_ACK_EVENT Ack = MakeAckEvent(TimeUs, PacketNum, PacketNum + 1, BytesAcked);
        CC->QuicCongestionControlOnDataAcknowledged(CC, &Ack);


        ExpectedAccumulator += BytesAcked;

        ExpectedAimdWindow += DatagramPayloadLength;
        ExpectedAccumulator -= ExpectedAimdWindow;

        ASSERT_EQ(Cubic->AimdWindow, ExpectedAimdWindow)
            << "AimdWindow mismatch after ACK " << (i + 1);
        ASSERT_EQ(Cubic->AimdAccumulator, ExpectedAccumulator)
            << "AimdAccumulator mismatch after ACK " << (i + 1);

        TimeUs += 50000;
        PacketNum += 2;
    }


    ASSERT_EQ(Cubic->AimdWindow, InitialAimdWindow + NumAcks * DatagramPayloadLength);
}









TEST_F(CubicTest, CongestionAvoidance_RenoFriendlyRegion)
{
    InitializeDefaultWithRtt(  3,  false);
    const uint16_t DatagramPayloadLength = QuicPathGetDatagramPayloadSize(&Connection.Paths.Paths[0]);

    uint32_t WindowAfterLoss = EnterCongestionAvoidance( 1200);












    CC->QuicCongestionControlOnDataSent(CC, 10000);

    QUIC_ACK_EVENT CongAvoidAck = MakeAckEvent(1051000, 21, 25, 10000);
    CC->QuicCongestionControlOnDataAcknowledged(CC, &CongAvoidAck);


    uint32_t ExpectedAimdWindow = WindowAfterLoss + DatagramPayloadLength;
    ASSERT_EQ(Cubic->AimdWindow, ExpectedAimdWindow);
    ASSERT_EQ(Cubic->CongestionWindow, ExpectedAimdWindow);
}









TEST_F(CubicTest, CongestionAvoidance_BoundedGrowthClamp)
{
    InitializeDefaultWithRtt(  10,  false);
    const uint16_t DatagramPayloadLength = QuicPathGetDatagramPayloadSize(&Connection.Paths.Paths[0]);


    uint32_t CW = 20000;
    Cubic->SlowStartThreshold = 10000;
    Cubic->CongestionWindow = CW;




    Cubic->WindowMax = UINT32_MAX;
    Cubic->BytesInFlightMax = 50000;

    uint64_t TimeNowUs = 30000000000ULL;
    Cubic->TimeOfCongAvoidStart = 1000000;
    Cubic->KCubic = 0;
    Cubic->TimeOfLastAckValid = TRUE;
    Cubic->TimeOfLastAck = TimeNowUs - 100000;

    uint32_t BytesToSend = 1200;
    CC->QuicCongestionControlOnDataSent(CC, BytesToSend);

    QUIC_ACK_EVENT AckEvent = MakeAckEvent(TimeNowUs, 10, 15, BytesToSend, 50000, 45000, FALSE);

    CC->QuicCongestionControlOnDataAcknowledged(CC, &AckEvent);







    uint32_t TargetWindow = CW + CW / 2;
    uint32_t ExpectedGrowth = (uint32_t)(((uint64_t)(TargetWindow - CW) * DatagramPayloadLength) / CW);
    ASSERT_EQ(Cubic->CongestionWindow, CW + ExpectedGrowth);
}







TEST_F(CubicTest, SpuriousCongestion_StateRollback)
{
    InitializeDefaultWithRtt(  20,   true);
    const uint16_t DatagramPayloadLength = QuicPathGetDatagramPayloadSize(&Connection.Paths.Paths[0]);
    uint32_t InitialWindow = DatagramPayloadLength * Settings.InitialWindowPackets;


    CC->QuicCongestionControlOnDataSent(CC, 10000);
    uint32_t WindowBeforeLoss = Cubic->CongestionWindow;
    ASSERT_EQ(WindowBeforeLoss, InitialWindow);
    Connection.Send.NextPacketNumber = 15;

    QUIC_LOSS_EVENT LossEvent = MakeLossEvent(2400, 10, 15);

    CC->QuicCongestionControlOnDataLost(CC, &LossEvent);


    uint32_t ExpectedWindowAfterLoss = WindowBeforeLoss * 7 / 10;
    uint32_t WindowAfterLoss = Cubic->CongestionWindow;
    ASSERT_EQ(WindowAfterLoss, ExpectedWindowAfterLoss);


    BOOLEAN SpuriousResult = CC->QuicCongestionControlOnSpuriousCongestionEvent(CC);


    ASSERT_EQ(Cubic->CongestionWindow, WindowBeforeLoss);
    ASSERT_FALSE(Cubic->IsInRecovery);
    ASSERT_FALSE(Cubic->HasHadCongestionEvent);


    ASSERT_FALSE(SpuriousResult);
}























TEST_F(CubicTest, HyStart_NotStartedToDone_ViaLoss)
{
    InitializeDefaultWithRtt(  20,   true);

    ASSERT_EQ(Cubic->HyStartState, HYSTART_NOT_STARTED);


    CC->QuicCongestionControlOnDataSent(CC, 8000);
    Connection.Send.NextPacketNumber = 10;

    QUIC_LOSS_EVENT LossEvent = MakeLossEvent(2400, 5, 10);
    CC->QuicCongestionControlOnDataLost(CC, &LossEvent);

    ASSERT_EQ(Cubic->HyStartState, HYSTART_DONE);
    ASSERT_EQ(Cubic->CWndSlowStartGrowthDivisor, 1u);
}







TEST_F(CubicTest, HyStart_NotStartedToDone_ViaECN)
{
    InitializeDefaultWithRtt(  20,   true);

    ASSERT_EQ(Cubic->HyStartState, HYSTART_NOT_STARTED);


    CC->QuicCongestionControlOnDataSent(CC, 8000);
    Connection.Send.NextPacketNumber = 15;

    QUIC_ECN_EVENT EcnEvent{};
    EcnEvent.LargestPacketNumberAcked = 10;
    EcnEvent.LargestSentPacketNumber = 15;

    CC->QuicCongestionControlOnEcn(CC, &EcnEvent);

    ASSERT_EQ(Cubic->HyStartState, HYSTART_DONE);
    ASSERT_EQ(Cubic->CWndSlowStartGrowthDivisor, 1u);
}








TEST_F(CubicTest, HyStart_ActiveToDone_ViaLoss)
{
    InitializeDefaultWithRtt(  10,  true);

    EnterHyStartActive();
    ASSERT_EQ(Cubic->HyStartState, HYSTART_ACTIVE);
    ASSERT_EQ(Cubic->CWndSlowStartGrowthDivisor, 4u);


    CC->QuicCongestionControlOnDataSent(CC, 5000);
    Connection.Send.NextPacketNumber = 30;

    QUIC_LOSS_EVENT LossEvent = MakeLossEvent(2400, 25, 30);
    CC->QuicCongestionControlOnDataLost(CC, &LossEvent);


    ASSERT_EQ(Cubic->HyStartState, HYSTART_DONE);
    ASSERT_EQ(Cubic->CWndSlowStartGrowthDivisor, 1u);
    ASSERT_TRUE(Cubic->IsInRecovery);
    ASSERT_TRUE(Cubic->HasHadCongestionEvent);
}






TEST_F(CubicTest, HyStart_ActiveToDone_ViaECN)
{
    InitializeDefaultWithRtt(  10,  true);

    EnterHyStartActive();
    ASSERT_EQ(Cubic->HyStartState, HYSTART_ACTIVE);
    ASSERT_EQ(Cubic->CWndSlowStartGrowthDivisor, 4u);


    Connection.Send.NextPacketNumber = 30;

    QUIC_ECN_EVENT EcnEvent{};
    EcnEvent.LargestPacketNumberAcked = 25;
    EcnEvent.LargestSentPacketNumber = 30;

    CC->QuicCongestionControlOnEcn(CC, &EcnEvent);


    ASSERT_EQ(Cubic->HyStartState, HYSTART_DONE);
    ASSERT_EQ(Cubic->CWndSlowStartGrowthDivisor, 1u);
    ASSERT_TRUE(Cubic->IsInRecovery);
}







TEST_F(CubicTest, HyStart_AnyToDone_ViaPersistentCongestion)
{
    InitializeDefaultWithRtt(  30,  true);
    const uint16_t DatagramPayloadLength = QuicPathGetDatagramPayloadSize(&Connection.Paths.Paths[0]);

    ASSERT_EQ(Cubic->HyStartState, HYSTART_NOT_STARTED);

    CC->QuicCongestionControlOnDataSent(CC, 15000);
    Connection.Send.NextPacketNumber = 20;


    QUIC_LOSS_EVENT PersistentLoss = MakeLossEvent(8000, 15, 20, TRUE);

    CC->QuicCongestionControlOnDataLost(CC, &PersistentLoss);


    ASSERT_EQ(Cubic->HyStartState, HYSTART_DONE);
    ASSERT_TRUE(Cubic->IsInPersistentCongestion);
    ASSERT_TRUE(Cubic->IsInRecovery);
    ASSERT_EQ(Cubic->CWndSlowStartGrowthDivisor, 1u);


    uint32_t ExpectedMinWindow = DatagramPayloadLength * QUIC_PERSISTENT_CONGESTION_WINDOW_PACKETS;
    ASSERT_EQ(Cubic->CongestionWindow, ExpectedMinWindow);
}






TEST_F(CubicTest, HyStart_TerminalState_DoneIsAbsorbing)
{
    InitializeDefaultWithRtt(  20,   true);


    CC->QuicCongestionControlOnDataSent(CC, 5000);
    Connection.Send.NextPacketNumber = 10;

    QUIC_LOSS_EVENT LossEvent = MakeLossEvent(2400, 5, 10);
    CC->QuicCongestionControlOnDataLost(CC, &LossEvent);
    ASSERT_EQ(Cubic->HyStartState, HYSTART_DONE);


    Connection.Send.NextPacketNumber = 20;
    QUIC_ACK_EVENT RecoveryExitAck = MakeAckEvent(1500000, 20, 25, 0, 50000, 48000);
    CC->QuicCongestionControlOnDataAcknowledged(CC, &RecoveryExitAck);
    ASSERT_FALSE(Cubic->IsInRecovery);


    CC->QuicCongestionControlOnDataSent(CC, 1200);
    QUIC_ACK_EVENT HighRttAck = MakeAckEvent(2000000, 25, 30, 1200, 50000, kHyStartRttAboveThreshold);
    CC->QuicCongestionControlOnDataAcknowledged(CC, &HighRttAck);
    ASSERT_EQ(Cubic->HyStartState, HYSTART_DONE);


    CC->QuicCongestionControlOnDataSent(CC, 3000);
    Connection.Send.NextPacketNumber = 40;
    QUIC_LOSS_EVENT SecondLoss = MakeLossEvent(1200, 35, 40);
    CC->QuicCongestionControlOnDataLost(CC, &SecondLoss);
    ASSERT_EQ(Cubic->HyStartState, HYSTART_DONE);
}






TEST_F(CubicTest, HyStart_DelayIncreaseDetection_TriggerActiveTransition)
{
    InitializeDefaultWithRtt(  10,  true);

    ASSERT_EQ(Cubic->HyStartState, HYSTART_NOT_STARTED);
    EnterHyStartActive();


    ASSERT_EQ(Cubic->HyStartState, HYSTART_ACTIVE);
    ASSERT_EQ(Cubic->CWndSlowStartGrowthDivisor, 4u);
    ASSERT_EQ(Cubic->ConservativeSlowStartRounds, 5u);
    ASSERT_EQ(Cubic->CssBaselineMinRtt, kHyStartRttAboveThreshold);
}







TEST_F(CubicTest, HyStart_RttDecreaseDetection_ReturnToNotStarted)
{
    InitializeDefaultWithRtt(  10,  true);

    ASSERT_EQ(Cubic->HyStartState, HYSTART_NOT_STARTED);
    EnterHyStartActive();
    ASSERT_EQ(Cubic->HyStartState, HYSTART_ACTIVE);




    {

        Connection.Send.NextPacketNumber = 200;

        uint32_t BytesToSend = 1200;
        CC->QuicCongestionControlOnDataSent(CC, BytesToSend);

        QUIC_ACK_EVENT AckEvent = MakeAckEvent(1200000, 100, 105, BytesToSend, 50000, kHyStartRttAboveThreshold);

        CC->QuicCongestionControlOnDataAcknowledged(CC, &AckEvent);



        ASSERT_EQ(Cubic->HyStartState, HYSTART_ACTIVE);
        ASSERT_EQ(Cubic->HyStartAckCount, 0u);
        ASSERT_EQ(Cubic->MinRttInLastRound, kHyStartRttAboveThreshold);
        ASSERT_EQ(Cubic->MinRttInCurrentRound, UINT64_MAX);
        ASSERT_EQ(Cubic->HyStartRoundEnd, 200u);
    }



    for (uint32_t i = 0; i < QUIC_HYSTART_DEFAULT_N_SAMPLING; i++) {
        uint32_t BytesToSend = 1200;
        CC->QuicCongestionControlOnDataSent(CC, BytesToSend);

        QUIC_ACK_EVENT AckEvent = MakeAckEvent(
            1300000 + (i * 10000), 110 + i, 115 + i, BytesToSend,
            50000, kHyStartRttDecrease);

        CC->QuicCongestionControlOnDataAcknowledged(CC, &AckEvent);
    }

    ASSERT_EQ(Cubic->HyStartAckCount, 8u);
    ASSERT_EQ(Cubic->MinRttInCurrentRound, kHyStartRttDecrease);




    {
        uint32_t BytesToSend = 1200;
        CC->QuicCongestionControlOnDataSent(CC, BytesToSend);

        QUIC_ACK_EVENT AckEvent = MakeAckEvent(1400000, 120, 125, BytesToSend, 50000, kHyStartRttDecrease + 1000);

        CC->QuicCongestionControlOnDataAcknowledged(CC, &AckEvent);


        ASSERT_EQ(Cubic->HyStartState, HYSTART_NOT_STARTED);
        ASSERT_EQ(Cubic->CWndSlowStartGrowthDivisor, 1u);
    }
}







TEST_F(CubicTest, HyStart_ConservativeSlowStartRounds_TransitionToDone)
{
    InitializeDefaultWithRtt(  10,  true);

    ASSERT_EQ(Cubic->HyStartState, HYSTART_NOT_STARTED);
    EnterHyStartActive();
    ASSERT_EQ(Cubic->HyStartState, HYSTART_ACTIVE);
    ASSERT_EQ(Cubic->ConservativeSlowStartRounds, QUIC_CONSERVATIVE_SLOW_START_DEFAULT_ROUNDS);




    for (uint32_t round = 0; round < QUIC_CONSERVATIVE_SLOW_START_DEFAULT_ROUNDS + 1; round++) {

        Connection.Send.NextPacketNumber = 100 + (round + 1) * 100;

        uint32_t BytesToSend = 1200;
        CC->QuicCongestionControlOnDataSent(CC, BytesToSend);


        QUIC_ACK_EVENT AckEvent = MakeAckEvent(
            1200000 + (round * 100000),
            Cubic->HyStartRoundEnd,
            Connection.Send.NextPacketNumber + 10,
            BytesToSend, 50000, kHyStartRttAboveThreshold);

        CC->QuicCongestionControlOnDataAcknowledged(
            CC,
            &AckEvent);

        if (round < QUIC_CONSERVATIVE_SLOW_START_DEFAULT_ROUNDS - 1) {

            ASSERT_EQ(Cubic->HyStartState, HYSTART_ACTIVE);
            ASSERT_EQ(Cubic->SlowStartThreshold, UINT32_MAX);
            ASSERT_EQ(Cubic->ConservativeSlowStartRounds, QUIC_CONSERVATIVE_SLOW_START_DEFAULT_ROUNDS - 1 - round);
        } else {


            ASSERT_EQ(Cubic->HyStartState, HYSTART_DONE);
            ASSERT_EQ(Cubic->ConservativeSlowStartRounds, 0u);

            ASSERT_EQ(Cubic->SlowStartThreshold, Cubic->CongestionWindow);
        }
    }
}

















TEST_F(CubicTest, CanSendScenarios)
{
    InitializeWithDefaults();
    uint32_t CongestionWindow = Cubic->CongestionWindow;



    CC->QuicCongestionControlOnDataSent(CC, CongestionWindow / 2);
    ASSERT_TRUE(CC->QuicCongestionControlCanSend(CC));



    CC->QuicCongestionControlOnDataSent(CC, CongestionWindow / 2);
    ASSERT_FALSE(CC->QuicCongestionControlCanSend(CC));



    CC->QuicCongestionControlOnDataSent(CC, 100);
    ASSERT_FALSE(CC->QuicCongestionControlCanSend(CC));


    CC->QuicCongestionControlSetExemption(CC, 2);
    ASSERT_TRUE(CC->QuicCongestionControlCanSend(CC));
}







TEST_F(CubicTest, GetSendAllowanceScenarios)
{
    InitializeWithDefaults();
    uint32_t CongestionWindow = Cubic->CongestionWindow;



    CC->QuicCongestionControlOnDataSent(CC, CongestionWindow);
    uint32_t Allowance = CC->QuicCongestionControlGetSendAllowance(CC, 1000, TRUE);
    ASSERT_EQ(Allowance, 0u);



    Connection.Settings.PacingEnabled = FALSE;
    QUIC_ACK_EVENT AckEvent = MakeAckEvent(1000000, 5, 10, CongestionWindow / 2);

    CC->QuicCongestionControlOnDataAcknowledged(CC, &AckEvent);

    uint32_t ExpectedAllowance = Cubic->CongestionWindow - Cubic->BytesInFlight;
    Allowance = CC->QuicCongestionControlGetSendAllowance(CC, 1000, TRUE);
    ASSERT_EQ(Allowance, ExpectedAllowance);


    Connection.Settings.PacingEnabled = TRUE;
    Connection.Paths.Paths[0].GotFirstRttSample = TRUE;
    Connection.Paths.Paths[0].SmoothedRtt = 50000;
    Allowance = CC->QuicCongestionControlGetSendAllowance(CC, 1000, FALSE);
    ASSERT_EQ(Allowance, ExpectedAllowance);
}








TEST_F(CubicTest, CongestionWindowCalculation)
{
    InitializeWithDefaults( 10, false, 1280);
    uint32_t CongestionWindow = CC->QuicCongestionControlGetCongestionWindow(CC);

    uint32_t ExpectedCongestionWindow = (1280 - kIPv6UdpOverhead) * 10;
    ASSERT_EQ(CongestionWindow, ExpectedCongestionWindow);
}






TEST_F(CubicTest, GetNetworkStatistics_RetrieveStats)
{
    InitializeWithDefaults(
        10,
        true,
        1280,
        1000,
        true,
        5000,
        true,
        4000,
        500
    );


    CC->QuicCongestionControlOnDataSent(CC, 8000);


    QUIC_NETWORK_STATISTICS NetworkStats;
    CxPlatZeroMemory(&NetworkStats, sizeof(NetworkStats));


    CC->QuicCongestionControlGetNetworkStatistics(&Connection,CC,&NetworkStats);


    ASSERT_EQ(NetworkStats.CongestionWindow, Cubic->CongestionWindow);
    ASSERT_EQ(NetworkStats.BytesInFlight, Cubic->BytesInFlight);
    ASSERT_EQ(NetworkStats.SmoothedRTT, 5000u);

    uint64_t ExpectedBandwidth = Cubic->CongestionWindow / Connection.Paths.Paths[0].SmoothedRtt;
    ASSERT_EQ(NetworkStats.Bandwidth, ExpectedBandwidth);

    ASSERT_EQ(NetworkStats.PostedBytes, 0u);
    ASSERT_EQ(NetworkStats.IdealBytes, 0u);
}







TEST_F(CubicTest, GetNetworkStatistics_ZeroSmoothedRtt_BandwidthIsZero)
{

    InitializeWithDefaults(
        10,
        false,
        1280,
        1000,
        false
    );

    ASSERT_EQ(Connection.Paths.Paths[0].SmoothedRtt, 0u);

    CC->QuicCongestionControlOnDataSent(CC, 5000);

    QUIC_NETWORK_STATISTICS NetworkStats;
    CxPlatZeroMemory(&NetworkStats, sizeof(NetworkStats));


    CC->QuicCongestionControlGetNetworkStatistics(&Connection, CC, &NetworkStats);

    ASSERT_EQ(NetworkStats.Bandwidth, 0u);
    ASSERT_EQ(NetworkStats.SmoothedRTT, 0u);
    ASSERT_EQ(NetworkStats.CongestionWindow, Cubic->CongestionWindow);
}







static QUIC_STATUS
QUIC_API
NetStatsDummyCallback(
    _In_ HQUIC ,
    _In_opt_ void* ,
    _Inout_ QUIC_CONNECTION_EVENT* )
{
    return QUIC_STATUS_SUCCESS;
}

TEST_F(CubicTest, OnDataAcknowledged_NetStats_ZeroSmoothedRtt_BandwidthIsZero)
{

    InitializeWithDefaults(
        10,
        false,
        1280,
        1000,
        false
    );



    Connection.Settings.NetStatsEventEnabled = TRUE;
    Connection.ClientCallbackHandler = NetStatsDummyCallback;

    ASSERT_EQ(Connection.Paths.Paths[0].SmoothedRtt, 0u);

    Cubic->BytesInFlight = 5000;


    QUIC_ACK_EVENT AckEvent = MakeAckEvent(
        1000000,
        5,
        10,
        1000,
        0,
        0,
        FALSE);


    CC->QuicCongestionControlOnDataAcknowledged(CC, &AckEvent);
}







TEST_F(CubicTest, CongestionControlOnSpuriousCongestionEvent)
{
    InitializeDefaultWithRtt(  10,  true);
    CC->QuicCongestionControlOnDataSent(CC, Cubic->CongestionWindow);
    Connection.Send.NextPacketNumber = 10;

    ASSERT_FALSE(CC->QuicCongestionControlOnSpuriousCongestionEvent(CC));
}






TEST_F(CubicTest, ZeroBytesAcked_EarlyExit)
{
    InitializeDefaultWithRtt(  10,  true);
    uint32_t InitialWindow = Cubic->CongestionWindow;


    CC->QuicCongestionControlOnDataSent(CC, 5000);

    QUIC_ACK_EVENT AckEvent = MakeAckEvent(1000000, 5, 10, 0);

    CC->QuicCongestionControlOnDataAcknowledged(CC, &AckEvent);


    ASSERT_EQ(Cubic->CongestionWindow, InitialWindow);
}







TEST_F(CubicTest, AppLimited_APICoverage)
{
    InitializeWithDefaults( 20);


    BOOLEAN IsAppLimited = CC->QuicCongestionControlIsAppLimited(CC);
    ASSERT_FALSE(IsAppLimited);


    CC->QuicCongestionControlSetAppLimited(CC);


    IsAppLimited = CC->QuicCongestionControlIsAppLimited(CC);
    ASSERT_FALSE(IsAppLimited);
}



















TEST_F(CubicTest, ResetScenarios)
{
    InitializeWithDefaults();
    const uint16_t DatagramPayloadLength = QuicPathGetDatagramPayloadSize(&Connection.Paths.Paths[0]);
    uint32_t ExpectedWindow = DatagramPayloadLength * Settings.InitialWindowPackets;



    CC->QuicCongestionControlOnDataSent(CC, 5000);


    QUIC_LOSS_EVENT LossEvent = MakeLossEvent(1200, 5, 10);

    CC->QuicCongestionControlOnDataLost(CC, &LossEvent);

    uint32_t BytesInFlightBefore = Cubic->BytesInFlight;

    CC->QuicCongestionControlReset(CC, FALSE);

    ASSERT_EQ(Cubic->SlowStartThreshold, UINT32_MAX);
    ASSERT_FALSE(Cubic->IsInRecovery);
    ASSERT_FALSE(Cubic->HasHadCongestionEvent);
    ASSERT_EQ(Cubic->LastSendAllowance, 0u);
    ASSERT_EQ(Cubic->BytesInFlight, BytesInFlightBefore);


    ASSERT_EQ(Cubic->CongestionWindow, ExpectedWindow);
    ASSERT_EQ(CC->QuicCongestionControlGetBytesInFlightMax(CC), ExpectedWindow / 2);


    ASSERT_EQ(Cubic->HyStartState, HYSTART_NOT_STARTED);
    ASSERT_EQ(Cubic->HyStartAckCount, 0u);

    ASSERT_EQ(Cubic->MinRttInCurrentRound, UINT64_MAX);




    ASSERT_EQ(Cubic->MinRttInLastRound, (uint64_t)UINT32_MAX);



    CC->QuicCongestionControlOnDataSent(CC, 5000);


    LossEvent.NumRetransmittableBytes = 1200;
    CC->QuicCongestionControlOnDataLost(CC, &LossEvent);

    CC->QuicCongestionControlReset(CC, TRUE);

    ASSERT_EQ(Cubic->SlowStartThreshold, UINT32_MAX);
    ASSERT_FALSE(Cubic->IsInRecovery);
    ASSERT_EQ(Cubic->BytesInFlight, 0u);


    ASSERT_EQ(Cubic->CongestionWindow, ExpectedWindow);
    ASSERT_EQ(CC->QuicCongestionControlGetBytesInFlightMax(CC), ExpectedWindow / 2);
    ASSERT_EQ(Cubic->HyStartState, HYSTART_NOT_STARTED);
    ASSERT_EQ(Cubic->HyStartAckCount, 0u);
    ASSERT_EQ(Cubic->MinRttInCurrentRound, UINT64_MAX);

    ASSERT_EQ(Cubic->MinRttInLastRound, (uint64_t)UINT32_MAX);
}








TEST_F(CubicTest, OnDataSent_IncrementsBytesInFlight)
{
    InitializeWithDefaults();


    uint32_t InitialBytesInFlightMax = CC->QuicCongestionControlGetBytesInFlightMax(CC);
    uint32_t SmallSend = 1500;

    CC->QuicCongestionControlOnDataSent(CC, SmallSend);

    ASSERT_EQ(Cubic->BytesInFlight, SmallSend);
    ASSERT_EQ(CC->QuicCongestionControlGetBytesInFlightMax(CC), InitialBytesInFlightMax);


    uint32_t LargeSend = InitialBytesInFlightMax;
    CC->QuicCongestionControlOnDataSent(CC, LargeSend);

    ASSERT_EQ(Cubic->BytesInFlight, SmallSend + LargeSend);
    ASSERT_EQ(CC->QuicCongestionControlGetBytesInFlightMax(CC), SmallSend + LargeSend);


    CC->QuicCongestionControlSetExemption(CC, 5);
    CC->QuicCongestionControlOnDataSent(CC, 1500);
    ASSERT_EQ(CC->QuicCongestionControlGetExemptions(CC), 4u);



    Cubic->LastSendAllowance = 2000;
    uint32_t TinySend = 500;
    CC->QuicCongestionControlOnDataSent(CC, TinySend);
    ASSERT_EQ(Cubic->LastSendAllowance, 2000u - TinySend);


    Cubic->LastSendAllowance = 1000;
    CC->QuicCongestionControlOnDataSent(CC, 3000);
    ASSERT_EQ(Cubic->LastSendAllowance, 0u);
}







TEST_F(CubicTest, OnDataInvalidated_DecrementsBytesInFlight)
{
    InitializeWithDefaults();


    CC->QuicCongestionControlOnDataSent(CC, 5000);
    uint32_t BytesToInvalidate = 2000;

    CC->QuicCongestionControlOnDataInvalidated(CC, BytesToInvalidate);

    ASSERT_EQ(Cubic->BytesInFlight, 3000u);
}







TEST_F(CubicTest, Pacing_SlowStartWindowEstimation)
{
    InitializeDefaultWithRtt(  10,  false);
    Connection.Settings.PacingEnabled = TRUE;



    CC->QuicCongestionControlOnDataSent(CC, Cubic->CongestionWindow / 2);

    uint32_t Allowance = CC->QuicCongestionControlGetSendAllowance(CC, 10000, TRUE);




    uint32_t CongestionWindow = Cubic->CongestionWindow;
    uint64_t SmoothedRtt = Connection.Paths.Paths[0].SmoothedRtt;
    uint32_t TimeSinceLastSend = 10000;
    uint32_t EstimatedWnd = 2 * CongestionWindow;
    uint32_t ExpectedAllowance = (uint32_t)(((uint64_t)EstimatedWnd * TimeSinceLastSend) / SmoothedRtt);
    ASSERT_EQ(Allowance, ExpectedAllowance);



    uint32_t CurrentWindow = Cubic->CongestionWindow;
    Cubic->SlowStartThreshold = CurrentWindow + (CurrentWindow / 2);





    uint32_t Allowance2 = CC->QuicCongestionControlGetSendAllowance(CC, 10000, TRUE);


    uint32_t AvailableWindow = Cubic->CongestionWindow - Cubic->BytesInFlight;
    uint32_t ExpectedAllowance2 = AvailableWindow;
    ASSERT_EQ(Allowance2, ExpectedAllowance2);
}






TEST_F(CubicTest, Pacing_CongestionAvoidanceEstimation)
{
    InitializeDefaultWithRtt(  10,  false);
    Connection.Settings.PacingEnabled = TRUE;




    uint32_t InitialWindow = Cubic->CongestionWindow;
    CC->QuicCongestionControlOnDataSent(CC, InitialWindow);
    Connection.Send.NextPacketNumber = 10;

    QUIC_LOSS_EVENT LossEvent = MakeLossEvent(1200, 5, 10);
    CC->QuicCongestionControlOnDataLost(CC, &LossEvent);

    uint32_t WindowAfterLoss = InitialWindow * 7 / 10;
    uint32_t BytesInFlightAfterLoss = InitialWindow - LossEvent.NumRetransmittableBytes;


    Connection.Send.NextPacketNumber = 15;
    uint32_t BytesAcked = WindowAfterLoss / 2;
    QUIC_ACK_EVENT AckEvent = MakeAckEvent(1100000, 15, 20, BytesAcked);
    CC->QuicCongestionControlOnDataAcknowledged(CC, &AckEvent);

    uint32_t BytesInFlightAfterAck = BytesInFlightAfterLoss - BytesAcked;










    uint32_t Allowance = CC->QuicCongestionControlGetSendAllowance(CC, 10000, TRUE);

    uint64_t EstimatedWnd = WindowAfterLoss + (WindowAfterLoss >> 2);
    uint32_t AvailableWindow = WindowAfterLoss - BytesInFlightAfterAck;
    uint32_t CalculatedAllowance = (uint32_t)((EstimatedWnd * 10000) / 50000);
    uint32_t ExpectedAllowance = (CalculatedAllowance > AvailableWindow) ? AvailableWindow : CalculatedAllowance;

    ASSERT_EQ(Allowance, ExpectedAllowance);
}







TEST_F(CubicTest, Pacing_LastSendAllowanceCarryover)
{
    InitializeDefaultWithRtt(  10,  false);
    Connection.Settings.PacingEnabled = TRUE;


    CC->QuicCongestionControlOnDataSent(CC, 1000);




    uint32_t Allowance1 = CC->QuicCongestionControlGetSendAllowance(CC, 1000, TRUE);
    ASSERT_EQ(Allowance1, (uint32_t)(((uint64_t)(2 * Cubic->CongestionWindow) * 1000) / 50000));





    uint32_t Allowance2 = CC->QuicCongestionControlGetSendAllowance(CC, 1000, TRUE);
    ASSERT_EQ(Allowance2, 2 * Allowance1);
    ASSERT_GT(Allowance2, Allowance1);
}







TEST_F(CubicTest, AIMD_AccumulatorBelowWindowPrior)
{
    InitializeDefaultWithRtt(  20,   true);



    EnterCongestionAvoidance();


    CC->QuicCongestionControlOnDataSent(CC, 3000);

    uint32_t BytesAcked = 600;
    QUIC_ACK_EVENT CongAvoidAck = MakeAckEvent(1100000, 16, 25, BytesAcked);

    ASSERT_EQ(Cubic->AimdAccumulator, 0u);

    CC->QuicCongestionControlOnDataAcknowledged(CC, &CongAvoidAck);


    ASSERT_EQ(Cubic->AimdAccumulator, BytesAcked / 2);
}







TEST_F(CubicTest, AIMD_AccumulatorAboveWindowPrior)
{
    InitializeDefaultWithRtt(  20,   true);

    EnterCongestionAvoidance();




    Cubic->AimdWindow = Cubic->WindowPrior;
    ASSERT_EQ(Cubic->AimdAccumulator, 0u);


    CC->QuicCongestionControlOnDataSent(CC, 3000);

    uint32_t BytesAcked = 1200;
    QUIC_ACK_EVENT CongAvoidAck = MakeAckEvent(1100000, 16, 25, BytesAcked);

    CC->QuicCongestionControlOnDataAcknowledged(CC, &CongAvoidAck);


    ASSERT_EQ(Cubic->AimdAccumulator, BytesAcked);
}









TEST_F(CubicTest, AIMD_AccumulatorTriggersWindowGrowth)
{
    InitializeDefaultWithRtt(  10,  true);
    const uint16_t DatagramPayloadLength = QuicPathGetDatagramPayloadSize(&Connection.Paths.Paths[0]);

    EnterCongestionAvoidance();





    uint32_t SmallAimdWindow = 100;
    Cubic->AimdWindow = SmallAimdWindow;
    Cubic->WindowPrior = SmallAimdWindow;
    Cubic->AimdAccumulator = 0;

    CC->QuicCongestionControlOnDataSent(CC, 3000);

    uint32_t BytesAcked = SmallAimdWindow + DatagramPayloadLength + 100;
    QUIC_ACK_EVENT GrowthAck = MakeAckEvent(1100000, 16, 25, BytesAcked);

    CC->QuicCongestionControlOnDataAcknowledged(CC, &GrowthAck);




    ASSERT_EQ(Cubic->AimdWindow, SmallAimdWindow + DatagramPayloadLength);
    ASSERT_EQ(Cubic->AimdAccumulator, BytesAcked - (SmallAimdWindow + DatagramPayloadLength));
}








TEST_F(CubicTest, CubicWindow_OverflowToBytesInFlightMax)
{
    InitializeDefaultWithRtt(  20,   true);
    const uint16_t DatagramPayloadLength = QuicPathGetDatagramPayloadSize(&Connection.Paths.Paths[0]);

    uint32_t WindowAfterLoss = EnterCongestionAvoidance();





    Cubic->WindowMax = UINT32_MAX;
    Cubic->KCubic = 500000;


    Cubic->TimeOfLastAckValid = FALSE;


    CC->QuicCongestionControlOnDataSent(CC, 3000);

    QUIC_ACK_EVENT OverflowAck = MakeAckEvent(1100000, 16, 25, 1200);

    CC->QuicCongestionControlOnDataAcknowledged(CC, &OverflowAck);




    ASSERT_FALSE(Cubic->IsInRecovery);



    ASSERT_EQ(
        Cubic->CongestionWindow,
        WindowAfterLoss + (uint32_t)((uint64_t)(WindowAfterLoss * 3 / 2 - WindowAfterLoss) * DatagramPayloadLength / WindowAfterLoss)
    );
}








TEST_F(CubicTest, TimeGap_IdlePeriodHandling)
{
    InitializeDefaultWithRtt(  20,   true);
    Connection.Paths.Paths[0].RttVariance = 5000;


    CC->QuicCongestionControlOnDataSent(CC, Cubic->CongestionWindow);
    Connection.Send.NextPacketNumber = 10;

    QUIC_LOSS_EVENT LossEvent = MakeLossEvent(1200, 5, 10);

    CC->QuicCongestionControlOnDataLost(
        CC, &LossEvent);
    ASSERT_TRUE(Cubic->IsInRecovery);


    Connection.Send.NextPacketNumber = 15;
    CC->QuicCongestionControlOnDataSent(CC, 5000);

    QUIC_ACK_EVENT ExitAck = MakeAckEvent(1050000, 11, 20, 1200);

    CC->QuicCongestionControlOnDataAcknowledged(CC, &ExitAck);
    ASSERT_FALSE(Cubic->IsInRecovery);
    ASSERT_TRUE(Cubic->TimeOfLastAckValid);

    uint64_t TimeOfCongAvoidBefore = Cubic->TimeOfCongAvoidStart;


    CC->QuicCongestionControlOnDataSent(CC, 3000);

    QUIC_ACK_EVENT NormalAck = MakeAckEvent(1100000, 14, 22, 1200);

    CC->QuicCongestionControlOnDataAcknowledged(CC, &NormalAck);


    ASSERT_EQ(Cubic->TimeOfCongAvoidStart, TimeOfCongAvoidBefore);

    TimeOfCongAvoidBefore = Cubic->TimeOfCongAvoidStart;



    CC->QuicCongestionControlOnDataSent(CC, 3000);

    QUIC_ACK_EVENT IdleAck = MakeAckEvent(6100000, 18, 25, 1200);

    CC->QuicCongestionControlOnDataAcknowledged(CC, &IdleAck);




    ASSERT_EQ(Cubic->TimeOfCongAvoidStart, TimeOfCongAvoidBefore + 5000000);
}















TEST_F(CubicTest, CongestionAvoidance_TimeGapOverflowProtection)
{
    InitializeDefaultWithRtt(  10,  false);
    Connection.Paths.Paths[0].RttVariance = 10000;


    Cubic->SlowStartThreshold = 10000;
    Cubic->CongestionWindow = 20000;


    uint64_t TimeNowUs = 5000000;
    Cubic->TimeOfCongAvoidStart = UINT64_MAX - 2000000;
    Cubic->TimeOfLastAckValid = TRUE;
    Cubic->TimeOfLastAck = TimeNowUs - 2000000;













    uint32_t BytesToSend = 1200;
    CC->QuicCongestionControlOnDataSent(CC, BytesToSend);

    QUIC_ACK_EVENT AckEvent = MakeAckEvent(TimeNowUs, 10, 15, BytesToSend, 50000, 45000, FALSE);

    CC->QuicCongestionControlOnDataAcknowledged(CC, &AckEvent);



    ASSERT_EQ(Cubic->TimeOfCongAvoidStart, TimeNowUs);
}










TEST_F(CubicTest, ECN_SpuriousRollbackRestoresStaleState)
{
    InitializeDefaultWithRtt(  10,  false);
    uint32_t PreEcnWindow = Cubic->CongestionWindow;


    CC->QuicCongestionControlOnDataSent(CC, 1200);
    Connection.Send.NextPacketNumber = 10;


    ASSERT_EQ(Cubic->PrevCongestionWindow, 0u);
    ASSERT_EQ(Cubic->PrevAimdWindow, 0u);
    ASSERT_EQ(Cubic->PrevSlowStartThreshold, 0u);


    QUIC_ECN_EVENT EcnEvent{};
    EcnEvent.LargestPacketNumberAcked = 5;
    EcnEvent.LargestSentPacketNumber = 10;

    CC->QuicCongestionControlOnEcn(CC, &EcnEvent);


    uint32_t PostEcnWindow = PreEcnWindow * 7 / 10;
    ASSERT_EQ(Cubic->CongestionWindow, PostEcnWindow);
    ASSERT_TRUE(Cubic->IsInRecovery);
    ASSERT_TRUE(Cubic->HasHadCongestionEvent);


    ASSERT_EQ(Cubic->PrevCongestionWindow, 0u);
    ASSERT_EQ(Cubic->PrevAimdWindow, 0u);



    CC->QuicCongestionControlOnSpuriousCongestionEvent(CC);


    ASSERT_FALSE(Cubic->IsInRecovery);
    ASSERT_FALSE(Cubic->HasHadCongestionEvent);



    ASSERT_NE(Cubic->CongestionWindow, PreEcnWindow);
    ASSERT_NE(Cubic->CongestionWindow, PostEcnWindow);
    ASSERT_EQ(Cubic->CongestionWindow, 0u);
    ASSERT_EQ(Cubic->AimdWindow, 0u);
    ASSERT_EQ(Cubic->SlowStartThreshold, 0u);
}







TEST_F(CubicTest, SlowStart_WindowOverflowAfterPersistentCongestion)
{
    InitializeDefaultWithRtt(  10,  false);

    const uint16_t DatagramPayloadLength = QuicPathGetDatagramPayloadSize(&Connection.Paths.Paths[0]);
    uint32_t InitialWindow = DatagramPayloadLength * Settings.InitialWindowPackets;
    ASSERT_EQ(Cubic->CongestionWindow, InitialWindow);


    CC->QuicCongestionControlOnDataSent(CC, 1200);
    Connection.Send.NextPacketNumber = 25;

    QUIC_LOSS_EVENT PersistentLoss = MakeLossEvent(1200, 20, 25, TRUE);

    CC->QuicCongestionControlOnDataLost(CC, &PersistentLoss);




    uint32_t ExpectedWindowAfterPC = DatagramPayloadLength * QUIC_PERSISTENT_CONGESTION_WINDOW_PACKETS;
    uint32_t ExpectedThresholdAfterPC = InitialWindow * 7 / 10;
    uint32_t WindowAfterPC = Cubic->CongestionWindow;
    uint32_t ThresholdAfterPC = Cubic->SlowStartThreshold;

    ASSERT_EQ(WindowAfterPC, ExpectedWindowAfterPC);
    ASSERT_EQ(ThresholdAfterPC, ExpectedThresholdAfterPC);

    ASSERT_EQ(Cubic->AimdWindow, ExpectedThresholdAfterPC);



    Connection.Send.NextPacketNumber = 30;
    CC->QuicCongestionControlOnDataSent(CC, 1200);

    QUIC_ACK_EVENT RecoveryExitAck = MakeAckEvent(1100000, 30, 31, 1200, 50000, 45000, FALSE);

    CC->QuicCongestionControlOnDataAcknowledged(CC, &RecoveryExitAck);


    ASSERT_FALSE(Cubic->IsInRecovery);
    ASSERT_EQ(Cubic->CongestionWindow, WindowAfterPC);



    uint32_t BytesToExceedThreshold = ThresholdAfterPC - WindowAfterPC + 1000;

    CC->QuicCongestionControlOnDataSent(CC, BytesToExceedThreshold);

    QUIC_ACK_EVENT LargeAck = MakeAckEvent(1200000, 30, 35, BytesToExceedThreshold, 50000, 45000, FALSE);




    CC->QuicCongestionControlOnDataAcknowledged(CC, &LargeAck);



    ASSERT_EQ(Cubic->TimeOfCongAvoidStart, LargeAck.TimeNow);


    ASSERT_EQ(Cubic->CongestionWindow, ThresholdAfterPC);
}
















TEST_F(CubicTest, HyStart_InitialStateVerification)
{
    InitializeDefaultWithRtt(  10,  true);
    const uint16_t DatagramPayloadLength = QuicPathGetDatagramPayloadSize(&Connection.Paths.Paths[0]);
    uint32_t InitialWindow = DatagramPayloadLength * Settings.InitialWindowPackets;


    ASSERT_EQ(Cubic->HyStartState, HYSTART_NOT_STARTED);
    ASSERT_EQ(Cubic->CWndSlowStartGrowthDivisor, 1u);
    ASSERT_EQ(Cubic->HyStartAckCount, 0u);
    ASSERT_EQ(Cubic->MinRttInLastRound, UINT64_MAX);
    ASSERT_EQ(Cubic->MinRttInCurrentRound, UINT64_MAX);
    ASSERT_EQ(Cubic->HyStartRoundEnd, 0u);

    ASSERT_EQ(Cubic->CongestionWindow, InitialWindow);
    ASSERT_EQ(Cubic->SlowStartThreshold, UINT32_MAX);
}








TEST_F(CubicTest, HyStart_Disabled_NoTransitions)
{
    InitializeDefaultWithRtt(  20,  false);


    ASSERT_EQ(Cubic->HyStartState, HYSTART_NOT_STARTED);





    for (int i = 0; i < 2; i++) {
        CC->QuicCongestionControlOnDataSent(CC, 1200);

        QUIC_ACK_EVENT AckEvent = MakeAckEvent(
            1000000 + (i * 10000), i, i + 5, 1200,
            50000, 50000 + (i * 2000));

        CC->QuicCongestionControlOnDataAcknowledged(CC, &AckEvent);


        ASSERT_EQ(Cubic->HyStartState, HYSTART_NOT_STARTED);
    }


    Connection.Send.NextPacketNumber = 20;


    CC->QuicCongestionControlOnDataSent(CC, 5000);

    QUIC_LOSS_EVENT LossEvent = MakeLossEvent(2400, 15, 20);

    CC->QuicCongestionControlOnDataLost(CC, &LossEvent);



    ASSERT_EQ(Cubic->HyStartState, HYSTART_NOT_STARTED);
    ASSERT_TRUE(Cubic->IsInRecovery);
}









TEST_F(CubicTest, HyStart_StateInvariant_GrowthDivisor)
{
    InitializeDefaultWithRtt(  20,   true);


    ASSERT_EQ(Cubic->HyStartState, HYSTART_NOT_STARTED);
    ASSERT_EQ(Cubic->CWndSlowStartGrowthDivisor, 1u);

    EnterHyStartActive();


    ASSERT_EQ(Cubic->HyStartState, HYSTART_ACTIVE);
    ASSERT_EQ(Cubic->CWndSlowStartGrowthDivisor, 4u);


    CC->QuicCongestionControlOnDataSent(CC, 5000);
    Connection.Send.NextPacketNumber = 30;
    QUIC_LOSS_EVENT LossEvent = MakeLossEvent(2400, 25, 30);
    CC->QuicCongestionControlOnDataLost(CC, &LossEvent);


    ASSERT_EQ(Cubic->HyStartState, HYSTART_DONE);
    ASSERT_EQ(Cubic->CWndSlowStartGrowthDivisor, 1u);
}






TEST_F(CubicTest, HyStart_RecoveryExit_StatePersistence)
{
    InitializeDefaultWithRtt(  20,  true);


    CC->QuicCongestionControlOnDataSent(CC, 8000);
    Connection.Send.NextPacketNumber = 10;

    QUIC_LOSS_EVENT LossEvent = MakeLossEvent(2400, 5, 10);

    CC->QuicCongestionControlOnDataLost(CC, &LossEvent);

    ASSERT_EQ(Cubic->HyStartState, HYSTART_DONE);
    ASSERT_TRUE(Cubic->IsInRecovery);


    Connection.Send.NextPacketNumber = 20;

    QUIC_ACK_EVENT ExitAck = MakeAckEvent(1100000, 20, 25, 1200, 50000, 48000);

    CC->QuicCongestionControlOnDataAcknowledged(CC, &ExitAck);


    ASSERT_FALSE(Cubic->IsInRecovery);
    ASSERT_EQ(Cubic->HyStartState, HYSTART_DONE);
}







TEST_F(CubicTest, HyStart_SpuriousCongestion_StateNotRolledBack)
{
    InitializeDefaultWithRtt(  25,  true);

    ASSERT_EQ(Cubic->HyStartState, HYSTART_NOT_STARTED);
    uint32_t WindowBeforeLoss = Cubic->CongestionWindow;


    CC->QuicCongestionControlOnDataSent(CC, 10000);
    Connection.Send.NextPacketNumber = 15;

    QUIC_LOSS_EVENT LossEvent = MakeLossEvent(3600, 10, 15);

    CC->QuicCongestionControlOnDataLost(CC, &LossEvent);

    ASSERT_EQ(Cubic->HyStartState, HYSTART_DONE);
    ASSERT_TRUE(Cubic->IsInRecovery);

    uint32_t ExpectedWindowAfterLoss = WindowBeforeLoss * 7 / 10;
    uint32_t WindowAfterLoss = Cubic->CongestionWindow;
    ASSERT_EQ(WindowAfterLoss, ExpectedWindowAfterLoss);


    CC->QuicCongestionControlOnSpuriousCongestionEvent(CC);


    ASSERT_EQ(Cubic->CongestionWindow, WindowBeforeLoss);
    ASSERT_FALSE(Cubic->IsInRecovery);


    ASSERT_EQ(Cubic->HyStartState, HYSTART_DONE);


    QUIC_ACK_EVENT AckEvent = MakeAckEvent(1200000, 20, 25, 1200, 50000, 55000);

    CC->QuicCongestionControlOnDataAcknowledged(CC, &AckEvent);


    ASSERT_EQ(Cubic->HyStartState, HYSTART_DONE);
}







TEST_F(CubicTest, HyStart_DelayIncreaseDetection_EtaCalculationAndCondition)
{
    InitializeDefaultWithRtt(  10,  true);


    ASSERT_EQ(Cubic->HyStartState, HYSTART_NOT_STARTED);
    ASSERT_EQ(Cubic->HyStartAckCount, 0u);



    Connection.Send.NextPacketNumber = 100;
    Cubic->HyStartRoundEnd = 100;


    Cubic->MinRttInLastRound = kHyStartBaselineRtt;




    for (uint32_t i = 0; i < QUIC_HYSTART_DEFAULT_N_SAMPLING; i++) {
        uint32_t BytesToSend = 1200;
        CC->QuicCongestionControlOnDataSent(CC, BytesToSend);

        QUIC_ACK_EVENT AckEvent = MakeAckEvent(
            1000000 + (i * 10000), 10 + i, 15 + i, BytesToSend,
            50000, kHyStartRttBelowThreshold);

        CC->QuicCongestionControlOnDataAcknowledged(CC, &AckEvent);
    }


    ASSERT_EQ(Cubic->HyStartAckCount, 8u);
    ASSERT_EQ(Cubic->HyStartState, HYSTART_NOT_STARTED);
    ASSERT_EQ(Cubic->MinRttInCurrentRound, kHyStartRttBelowThreshold);



    {
        uint32_t BytesToSend = 1200;
        CC->QuicCongestionControlOnDataSent(CC, BytesToSend);


        QUIC_ACK_EVENT AckEvent = MakeAckEvent(1100000, 20, 25, BytesToSend, 50000, kHyStartRttBelowThreshold + 1000);

        CC->QuicCongestionControlOnDataAcknowledged(CC, &AckEvent);


        ASSERT_EQ(Cubic->HyStartState, HYSTART_NOT_STARTED);
        ASSERT_EQ(Cubic->HyStartAckCount, 8u);
    }
}

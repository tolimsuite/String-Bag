#pragma once

#if defined(__cplusplus)
extern "C" {
#endif

typedef enum QUIC_CUBIC_HYSTART_STATE {
    HYSTART_NOT_STARTED = 0,
    HYSTART_ACTIVE = 1,
    HYSTART_DONE = 2
} QUIC_CUBIC_HYSTART_STATE;

typedef struct QUIC_CONGESTION_CONTROL_CUBIC {





    BOOLEAN HasHadCongestionEvent : 1;





    BOOLEAN IsInRecovery : 1;





    BOOLEAN IsInPersistentCongestion : 1;




    BOOLEAN TimeOfLastAckValid : 1;




    uint32_t InitialWindowPackets;




    uint32_t SendIdleTimeoutMs;

    uint32_t CongestionWindow;
    uint32_t PrevCongestionWindow;
    uint32_t SlowStartThreshold;
    uint32_t PrevSlowStartThreshold;
    uint32_t AimdWindow;
    uint32_t PrevAimdWindow;
    uint32_t AimdAccumulator;









    uint32_t BytesInFlight;
    uint32_t BytesInFlightMax;




    uint32_t LastSendAllowance;







    uint8_t Exemptions;

    uint64_t TimeOfLastAck;
    uint64_t TimeOfCongAvoidStart;
    uint32_t KCubic;
    uint32_t PrevKCubic;
    uint32_t WindowPrior;
    uint32_t PrevWindowPrior;
    uint32_t WindowMax;
    uint32_t PrevWindowMax;
    uint32_t WindowLastMax;
    uint32_t PrevWindowLastMax;




    QUIC_CUBIC_HYSTART_STATE HyStartState;
    uint32_t HyStartAckCount;
    uint64_t MinRttInLastRound;
    uint64_t MinRttInCurrentRound;
    uint64_t CssBaselineMinRtt;
    uint64_t HyStartRoundEnd;
    uint32_t CWndSlowStartGrowthDivisor;
    uint32_t ConservativeSlowStartRounds;






    uint64_t RecoverySentPacketNumber;

} QUIC_CONGESTION_CONTROL_CUBIC;

_IRQL_requires_max_(DISPATCH_LEVEL)
void
CubicCongestionControlInitialize(
    _In_ QUIC_CONGESTION_CONTROL* Cc,
    _In_ const QUIC_SETTINGS_INTERNAL* Settings
    );

#if defined(__cplusplus)
}
#endif

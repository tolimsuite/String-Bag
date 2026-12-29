#ifdef QUIC_CLOG
#include "connection.h.clog.h"
#endif

typedef struct QUIC_LISTENER QUIC_LISTENER;




#define QUIC_CLOSE_SILENT                   0x00000001U
#define QUIC_CLOSE_SEND_NOTIFICATION        0x00000002U
#define QUIC_CLOSE_APPLICATION              0x00000004U
#define QUIC_CLOSE_REMOTE                   0x00000008U
#define QUIC_CLOSE_QUIC_STATUS              0x00000010U

#define QUIC_CLOSE_INTERNAL QUIC_CLOSE_SEND_NOTIFICATION
#define QUIC_CLOSE_INTERNAL_SILENT (QUIC_CLOSE_INTERNAL | QUIC_CLOSE_SILENT)





typedef union QUIC_CONNECTION_STATE {
    uint64_t Flags;
    struct {
        BOOLEAN Allocated       : 1;
        BOOLEAN Initialized     : 1;
        BOOLEAN Started         : 1;
        BOOLEAN Connected       : 1;
        BOOLEAN ClosedLocally   : 1;
        BOOLEAN ClosedRemotely  : 1;
        BOOLEAN ClosedSilently  : 1;
        BOOLEAN AppClosed       : 1;
        BOOLEAN ShutdownComplete : 1;
        BOOLEAN HandleClosed    : 1;
        BOOLEAN Freed           : 1;
        BOOLEAN Partitioned     : 1;
        BOOLEAN CloseAsync      : 1;





        BOOLEAN Disable1RttEncrytion : 1;







        BOOLEAN ExternalOwner : 1;





        BOOLEAN Registered : 1;






        BOOLEAN GotFirstServerResponse : 1;




        BOOLEAN HandshakeUsedRetryPacket : 1;




        BOOLEAN HandshakeConfirmed : 1;




        BOOLEAN ListenerAccepted : 1;






        BOOLEAN LocalAddressSet : 1;







        BOOLEAN RemoteAddressSet : 1;




        BOOLEAN PeerTransportParameterValid : 1;




        BOOLEAN UpdateWorker : 1;




        BOOLEAN ShutdownCompleteTimedOut : 1;




        BOOLEAN ProcessShutdownComplete : 1;




        BOOLEAN ShareBinding : 1;




        BOOLEAN TestTransportParameterSet : 1;





        BOOLEAN UseRoundRobinStreamScheduling : 1;






        BOOLEAN ResumptionEnabled : 1;





        BOOLEAN InlineApiExecution : 1;



        BOOLEAN CompatibleVerNegotiationAttempted : 1;






        BOOLEAN CompatibleVerNegotiationCompleted : 1;




        BOOLEAN LocalInterfaceSet : 1;




        BOOLEAN FixedBit : 1;




        BOOLEAN ReliableResetStreamNegotiated : 1;




        BOOLEAN TimestampSendNegotiated : 1;




        BOOLEAN TimestampRecvNegotiated : 1;





        BOOLEAN DelayedApplicationError : 1;







        BOOLEAN GotAuthenticatedPacket : 1;

#ifdef CxPlatVerifierEnabledByAddr



        BOOLEAN IsVerifying : 1;
#endif

#if QUIC_TEST_DISABLE_VNE_TP_GENERATION




        BOOLEAN DisableVneTp : 1;
#endif
    };
} QUIC_CONNECTION_STATE;

CXPLAT_STATIC_ASSERT(sizeof(QUIC_CONNECTION_STATE) == sizeof(uint64_t), "Ensure correct size/type");




typedef enum QUIC_CONNECTION_REF {

    QUIC_CONN_REF_HANDLE_OWNER,
    QUIC_CONN_REF_LOOKUP_TABLE,
    QUIC_CONN_REF_LOOKUP_RESULT,
    QUIC_CONN_REF_WORKER,
    QUIC_CONN_REF_TIMER_WHEEL,
    QUIC_CONN_REF_ROUTE,
    QUIC_CONN_REF_STREAM,

    QUIC_CONN_REF_COUNT

} QUIC_CONNECTION_REF;




typedef struct QUIC_CONN_STATS {

    uint64_t CorrelationId;

    uint32_t VersionNegotiation     : 1;
    uint32_t StatelessRetry         : 1;
    uint32_t ResumptionAttempted    : 1;
    uint32_t ResumptionSucceeded    : 1;
    uint32_t GreaseBitNegotiated    : 1;
    uint32_t EncryptionOffloaded    : 1;




    uint32_t QuicVersion;




    struct {
        uint64_t Start;
        uint64_t InitialFlightEnd;
        uint64_t HandshakeFlightEnd;
        int64_t PhaseShift;
    } Timing;

    struct {
        uint32_t LastQueueTime;
        uint64_t DrainCount;
        uint64_t OperationCount;
        uint32_t QueueDelayAvgUs;
        uint32_t QueueDelayMaxUs;
        uint32_t SendQueueDelayAvgUs;
        uint32_t SendQueueDelayMaxUs;
        uint32_t ReceiveQueueDelayAvgUs;
        uint32_t ReceiveQueueDelayMaxUs;
    } Schedule;

    struct {
        uint32_t ClientFlight1Bytes;
        uint32_t ServerFlight1Bytes;
        uint32_t ClientFlight2Bytes;
        uint8_t HandshakeHopLimitTTL;
    } Handshake;

    struct {
        uint64_t TotalPackets;
        uint64_t RetransmittablePackets;
        uint64_t SuspectedLostPackets;
        uint64_t SpuriousLostPackets;

        uint64_t TotalBytes;
        uint64_t TotalStreamBytes;

        uint32_t CongestionCount;
        uint32_t EcnCongestionCount;
        uint32_t PersistentCongestionCount;
    } Send;

    struct {
        uint64_t TotalPackets;
        uint64_t ReorderedPackets;
        uint64_t DroppedPackets;
        uint64_t DuplicatePackets;
        uint64_t DecryptionFailures;
        uint64_t ValidPackets;
        uint64_t ValidAckFrames;

        uint64_t TotalBytes;
        uint64_t TotalStreamBytes;
    } Recv;

    struct {
        uint32_t KeyUpdateCount;
        uint32_t DestCidUpdateCount;
    } Misc;

} QUIC_CONN_STATS;






typedef struct QUIC_CONNECTION {

#ifdef __cplusplus
    struct QUIC_HANDLE _;
#else
    struct QUIC_HANDLE;
#endif




    CXPLAT_LIST_ENTRY RegistrationLink;

#if DEBUG



    CXPLAT_LIST_ENTRY DbgObjectLink;
#endif





    CXPLAT_LIST_ENTRY WorkerLink;




    CXPLAT_LIST_ENTRY TimerLink;




    QUIC_WORKER* Worker;






    QUIC_PARTITION* Partition;




    QUIC_REGISTRATION* Registration;




    QUIC_CONFIGURATION* Configuration;





    QUIC_SETTINGS_INTERNAL Settings;




    long RefCount;

#if DEBUG





    CXPLAT_REF_COUNT RefTypeBiasedCount[QUIC_CONN_REF_COUNT];
#endif




    QUIC_CONNECTION_STATE State;




    CXPLAT_THREAD_ID WorkerThreadID;




    uint8_t ServerID[QUIC_MAX_CID_SID_LENGTH];




    uint16_t PartitionID;




    uint8_t DestCidCount;




    uint8_t DestCidsPendingDeletionCount;




    uint8_t RetiredSourceCidCount;





    uint8_t SourceCidLimit;





    BOOLEAN WorkerProcessing : 1;
    BOOLEAN HasQueuedWork : 1;
    BOOLEAN HasPriorityWork : 1;




    uint8_t OutFlowBlockedReasons;





    uint8_t AckDelayExponent;





    uint8_t PacketTolerance;






    uint8_t PeerPacketTolerance;








    uint8_t ReorderingThreshold;





    uint8_t PeerReorderingThreshold;





    uint8_t DSCP;




    uint64_t SendAckFreqSeqNum;




    uint64_t NextRecvAckFreqSeqNum;




    QUIC_VAR_INT NextSourceCidSequenceNumber;





    QUIC_VAR_INT RetirePriorTo;




    QUIC_PATH_SET Paths;




    CXPLAT_SLIST_ENTRY SourceCids;




    CXPLAT_LIST_ENTRY DestCids;






    CXPLAT_LIST_ENTRY DestCidsPendingDeletion;




    QUIC_CID* OrigDestCID;






    uint8_t CibirId[2 + QUIC_MAX_CIBIR_LENGTH];





    uint64_t ExpirationTimes[QUIC_CONN_TIMER_COUNT];




    uint64_t EarliestExpirationTime;





    uint64_t LastCloseResponseTimeUs;




    uint32_t ReceiveQueueCount;
    uint32_t ReceiveQueueByteCount;
    QUIC_RX_PACKET* ReceiveQueue;
    QUIC_RX_PACKET** ReceiveQueueTail;
    CXPLAT_DISPATCH_LOCK ReceiveQueueLock;




    QUIC_OPERATION_QUEUE OperQ;
    QUIC_OPERATION BackUpOper;
    QUIC_API_CONTEXT BackupApiContext;
    uint16_t BackUpOperUsed;
    QUIC_OPERATION CloseOper;
    QUIC_API_CONTEXT CloseApiContext;




    QUIC_STATUS CloseStatus;




    QUIC_VAR_INT CloseErrorCode;




    _Null_terminated_
    char* CloseReasonPhrase;




    _Field_z_
    const char* RemoteServerName;





    QUIC_REMOTE_HASH_ENTRY* RemoteHashEntry;




    QUIC_TRANSPORT_PARAMETERS PeerTransportParams;





    QUIC_RANGE DecodedAckRanges;




    QUIC_STREAM_SET Streams;




    QUIC_CONGESTION_CONTROL CongestionControl;




    QUIC_LOSS_DETECTION LossDetection;




    QUIC_PACKET_SPACE* Packets[QUIC_ENCRYPT_LEVEL_COUNT];




    QUIC_CRYPTO Crypto;




    QUIC_SEND Send;
    QUIC_SEND_BUFFER SendBuffer;




    QUIC_DATAGRAM Datagram;




    QUIC_CONNECTION_CALLBACK_HANDLER ClientCallbackHandler;





    QUIC_TRANSPORT_PARAMETERS* HandshakeTP;




    QUIC_CONN_STATS Stats;




    QUIC_PRIVATE_TRANSPORT_PARAMETER TestTransportParameter;





    QUIC_TLS_SECRETS* TlsSecrets;




    uint32_t PreviousQuicVersion;





    uint32_t OriginalQuicVersion;




    uint16_t KeepAlivePadding;




    struct {
        QUIC_FLOW_BLOCKED_TIMING_TRACKER Scheduling;
        QUIC_FLOW_BLOCKED_TIMING_TRACKER Pacing;
        QUIC_FLOW_BLOCKED_TIMING_TRACKER AmplificationProt;
        QUIC_FLOW_BLOCKED_TIMING_TRACKER CongestionControl;
        QUIC_FLOW_BLOCKED_TIMING_TRACKER FlowControl;
    } BlockedTimings;

} QUIC_CONNECTION;

typedef struct QUIC_SERIALIZED_RESUMPTION_STATE {

    uint32_t QuicVersion;
    QUIC_TRANSPORT_PARAMETERS TransportParameters;
    uint16_t ServerNameLength;
    uint8_t Buffer[0];

} QUIC_SERIALIZED_RESUMPTION_STATE;




#define QUIC_CONN_HANDSHAKE_MEMORY_USAGE \
( \
    sizeof(QUIC_CONNECTION) + \
    QUIC_MAX_TLS_SERVER_SEND_BUFFER + \
    QUIC_DEFAULT_STREAM_RECV_BUFFER_SIZE + \
    16384  + \
    1024  \
)

#if DEBUG
#define QUIC_CONN_VERIFY(Connection, Expr) CXPLAT_FRE_ASSERT(Expr)
#elif defined(CxPlatVerifierEnabledByAddr)
#define QUIC_CONN_VERIFY(Connection, Expr) \
    if (Connection->State.IsVerifying) { CXPLAT_FRE_ASSERT(Expr); }
#elif defined(CxPlatVerifierEnabled)
#define QUIC_CONN_VERIFY(Connection, Expr) \
    if (MsQuicLib.IsVerifying) { CXPLAT_FRE_ASSERT(Expr); }
#else
#define QUIC_CONN_VERIFY(Connection, Expr)
#endif

#define QuicConnAllocOperation(Connection, Type) \
    QuicOperationAlloc((Connection)->Partition, (Type))




QUIC_INLINE
BOOLEAN
QuicConnIsServer(
    _In_ const QUIC_CONNECTION * const Connection
    )
{
    return ((QUIC_HANDLE*)Connection)->Type == QUIC_HANDLE_TYPE_CONNECTION_SERVER;
}




QUIC_INLINE
BOOLEAN
QuicConnIsClient(
    _In_ const QUIC_CONNECTION * const Connection
    )
{
    return ((QUIC_HANDLE*)Connection)->Type == QUIC_HANDLE_TYPE_CONNECTION_CLIENT;
}




QUIC_INLINE
BOOLEAN
QuicConnIsClosed(
    _In_ const QUIC_CONNECTION * const Connection
    )
{

    return Connection->State.ClosedLocally || Connection->State.ClosedRemotely;
}




QUIC_INLINE
_Ret_notnull_
QUIC_CONNECTION*
QuicStreamSetGetConnection(
    _In_ QUIC_STREAM_SET* StreamSet
    )
{
    return CXPLAT_CONTAINING_RECORD(StreamSet, QUIC_CONNECTION, Streams);
}




QUIC_INLINE
_Ret_notnull_
QUIC_CONNECTION*
QuicCryptoGetConnection(
    _In_ QUIC_CRYPTO* Crypto
    )
{
    return CXPLAT_CONTAINING_RECORD(Crypto, QUIC_CONNECTION, Crypto);
}




QUIC_INLINE
_Ret_notnull_
QUIC_CONNECTION*
QuicSendGetConnection(
    _In_ QUIC_SEND* Send
    )
{
    return CXPLAT_CONTAINING_RECORD(Send, QUIC_CONNECTION, Send);
}




QUIC_INLINE
_Ret_notnull_
QUIC_CONNECTION*
QuicCongestionControlGetConnection(
    _In_ const QUIC_CONGESTION_CONTROL* Cc
    )
{
    return CXPLAT_CONTAINING_RECORD(Cc, QUIC_CONNECTION, CongestionControl);
}




QUIC_INLINE
_Ret_notnull_
QUIC_CONNECTION*
QuicLossDetectionGetConnection(
    _In_ QUIC_LOSS_DETECTION* LossDetection
    )
{
    return CXPLAT_CONTAINING_RECORD(LossDetection, QUIC_CONNECTION, LossDetection);
}




QUIC_INLINE
_Ret_notnull_
QUIC_CONNECTION*
QuicDatagramGetConnection(
    _In_ const QUIC_DATAGRAM* const Datagram
    )
{
    return CXPLAT_CONTAINING_RECORD(Datagram, QUIC_CONNECTION, Datagram);
}

QUIC_INLINE
void
QuicConnLogOutFlowStats(
    _In_ const QUIC_CONNECTION* const Connection
    )
{
    if (!QuicTraceEventEnabled(ConnOutFlowStats)) {
        return;
    }

    QuicCongestionControlLogOutFlowStatus(&Connection->CongestionControl);

    uint64_t FcAvailable, SendWindow;
    QuicStreamSetGetFlowControlSummary(
        &Connection->Streams,
        &FcAvailable,
        &SendWindow);

    QuicTraceEvent(
        ConnOutFlowStreamStats,
        "[conn][%p] OUT: StreamFC=%llu StreamSendWindow=%llu",
        Connection,
        FcAvailable,
        SendWindow);
}

QUIC_INLINE
void
QuicConnLogInFlowStats(
    _In_ const QUIC_CONNECTION* const Connection
    )
{
    UNREFERENCED_PARAMETER(Connection);
    QuicTraceEvent(
        ConnInFlowStats,
        "[conn][%p] IN: BytesRecv=%llu",
        Connection,
        Connection->Stats.Recv.TotalBytes);
}

QUIC_INLINE
void
QuicConnLogStatistics(
    _In_ const QUIC_CONNECTION* const Connection
    )
{
    const QUIC_PATH* Path = QuicPathGetActive(&Connection->Paths);
    UNREFERENCED_PARAMETER(Path);

    QuicTraceEvent(
        ConnStatsV3,
        "[conn][%p] STATS: SRtt=%llu CongestionCount=%u PersistentCongestionCount=%u SendTotalBytes=%llu RecvTotalBytes=%llu CongestionWindow=%u Cc=%s EcnCongestionCount=%u",
        Connection,
        Path->SmoothedRtt,
        Connection->Stats.Send.CongestionCount,
        Connection->Stats.Send.PersistentCongestionCount,
        Connection->Stats.Send.TotalBytes,
        Connection->Stats.Recv.TotalBytes,
        QuicCongestionControlGetCongestionWindow(&Connection->CongestionControl),
        Connection->CongestionControl.Name,
        Connection->Stats.Send.EcnCongestionCount);

    QuicTraceEvent(
        ConnPacketStats,
        "[conn][%p] STATS: SendTotalPackets=%llu SendSuspectedLostPackets=%llu SendSpuriousLostPackets=%llu RecvTotalPackets=%llu RecvReorderedPackets=%llu RecvDroppedPackets=%llu RecvDuplicatePackets=%llu RecvDecryptionFailures=%llu",
        Connection,
        Connection->Stats.Send.TotalPackets,
        Connection->Stats.Send.SuspectedLostPackets,
        Connection->Stats.Send.SpuriousLostPackets,
        Connection->Stats.Recv.TotalPackets,
        Connection->Stats.Recv.ReorderedPackets,
        Connection->Stats.Recv.DroppedPackets,
        Connection->Stats.Recv.DuplicatePackets,
        Connection->Stats.Recv.DecryptionFailures);
}

QUIC_INLINE
BOOLEAN
QuicConnAddOutFlowBlockedReason(
    _In_ QUIC_CONNECTION* Connection,
    _In_ QUIC_FLOW_BLOCK_REASON Reason
    )
{
    CXPLAT_DBG_ASSERTMSG(
        (Reason & (Reason - 1)) == 0,
        "More than one reason is not allowed");
    if (!(Connection->OutFlowBlockedReasons & Reason)) {
        uint64_t Now = CxPlatTimeUs64();
        if (Reason & QUIC_FLOW_BLOCKED_PACING) {
            Connection->BlockedTimings.Pacing.LastStartTimeUs = Now;
        }
        if (Reason & QUIC_FLOW_BLOCKED_SCHEDULING) {
            Connection->BlockedTimings.Scheduling.LastStartTimeUs = Now;
        }
        if (Reason & QUIC_FLOW_BLOCKED_AMPLIFICATION_PROT) {
            Connection->BlockedTimings.AmplificationProt.LastStartTimeUs = Now;
        }
        if (Reason & QUIC_FLOW_BLOCKED_CONGESTION_CONTROL) {
            Connection->BlockedTimings.CongestionControl.LastStartTimeUs = Now;
        }
        if (Reason & QUIC_FLOW_BLOCKED_CONN_FLOW_CONTROL) {
            Connection->BlockedTimings.FlowControl.LastStartTimeUs = Now;
        }

        Connection->OutFlowBlockedReasons |= Reason;
        QuicTraceEvent(
            ConnOutFlowBlocked,
            "[conn][%p] Send Blocked Flags: %hhu",
            Connection,
            Connection->OutFlowBlockedReasons);
        return TRUE;
    }
    return FALSE;
}

QUIC_INLINE
BOOLEAN
QuicConnRemoveOutFlowBlockedReason(
    _In_ QUIC_CONNECTION* Connection,
    _In_ QUIC_FLOW_BLOCK_REASON Reason
    )
{
    if ((Connection->OutFlowBlockedReasons & Reason)) {
        uint64_t Now = CxPlatTimeUs64();
        if ((Connection->OutFlowBlockedReasons & QUIC_FLOW_BLOCKED_PACING) &&
            (Reason & QUIC_FLOW_BLOCKED_PACING)) {
            Connection->BlockedTimings.Pacing.CumulativeTimeUs +=
                CxPlatTimeDiff64(Connection->BlockedTimings.Pacing.LastStartTimeUs, Now);
            Connection->BlockedTimings.Pacing.LastStartTimeUs = 0;
        }
        if ((Connection->OutFlowBlockedReasons & QUIC_FLOW_BLOCKED_SCHEDULING) &&
            (Reason & QUIC_FLOW_BLOCKED_SCHEDULING)) {
            Connection->BlockedTimings.Scheduling.CumulativeTimeUs +=
                CxPlatTimeDiff64(Connection->BlockedTimings.Scheduling.LastStartTimeUs, Now);
            Connection->BlockedTimings.Scheduling.LastStartTimeUs = 0;
        }
        if ((Connection->OutFlowBlockedReasons & QUIC_FLOW_BLOCKED_AMPLIFICATION_PROT) &&
            (Reason & QUIC_FLOW_BLOCKED_AMPLIFICATION_PROT)) {
            Connection->BlockedTimings.AmplificationProt.CumulativeTimeUs +=
                CxPlatTimeDiff64(Connection->BlockedTimings.AmplificationProt.LastStartTimeUs, Now);
            Connection->BlockedTimings.AmplificationProt.LastStartTimeUs = 0;
        }
        if ((Connection->OutFlowBlockedReasons & QUIC_FLOW_BLOCKED_CONGESTION_CONTROL) &&
            (Reason & QUIC_FLOW_BLOCKED_CONGESTION_CONTROL)) {
            Connection->BlockedTimings.CongestionControl.CumulativeTimeUs +=
                CxPlatTimeDiff64(Connection->BlockedTimings.CongestionControl.LastStartTimeUs, Now);
            Connection->BlockedTimings.CongestionControl.LastStartTimeUs = 0;
        }
        if ((Connection->OutFlowBlockedReasons & QUIC_FLOW_BLOCKED_CONN_FLOW_CONTROL) &&
            (Reason & QUIC_FLOW_BLOCKED_CONN_FLOW_CONTROL)) {
            Connection->BlockedTimings.FlowControl.CumulativeTimeUs +=
                CxPlatTimeDiff64(Connection->BlockedTimings.FlowControl.LastStartTimeUs, Now);
            Connection->BlockedTimings.FlowControl.LastStartTimeUs = 0;
        }

        Connection->OutFlowBlockedReasons &= ~Reason;
        QuicTraceEvent(
            ConnOutFlowBlocked,
            "[conn][%p] Send Blocked Flags: %hhu",
            Connection,
            Connection->OutFlowBlockedReasons);
        return TRUE;
    }
    return FALSE;
}






_IRQL_requires_max_(DISPATCH_LEVEL)
_Must_inspect_result_
_Success_(return == QUIC_STATUS_SUCCESS)
QUIC_STATUS
QuicConnAlloc(
    _In_ QUIC_REGISTRATION* Registration,
    _In_ QUIC_PARTITION* Partition,
    _In_opt_ QUIC_WORKER* Worker,
    _In_opt_ const QUIC_RX_PACKET* Packet,
    _Outptr_ _At_(*NewConnection, __drv_allocatesMem(Mem))
        QUIC_CONNECTION** NewConnection
    );




_IRQL_requires_max_(DISPATCH_LEVEL)
void
QuicConnFree(
    _In_ __drv_freesMem(Mem) QUIC_CONNECTION* Connection
    );




_IRQL_requires_max_(DISPATCH_LEVEL)
void
QuicConnCloseHandle(
    _In_ QUIC_CONNECTION* Connection
    );

_IRQL_requires_max_(PASSIVE_LEVEL)
void
QuicConnOnShutdownComplete(
    _In_ QUIC_CONNECTION* Connection
    );

#if DEBUG
_IRQL_requires_max_(DISPATCH_LEVEL)
QUIC_INLINE
void
QuicConnValidate(
    _In_ QUIC_CONNECTION* Connection
    )
{
    CXPLAT_FRE_ASSERT(!Connection->State.Freed);
}
#else
#define QuicConnValidate(Connection)
#endif




_IRQL_requires_max_(DISPATCH_LEVEL)
QUIC_INLINE
void
QuicConnAddRef(
    _In_ QUIC_CONNECTION* Connection,
    _In_ QUIC_CONNECTION_REF Ref
    )
{
    QuicConnValidate(Connection);

#if DEBUG
    CxPlatRefIncrement(&Connection->RefTypeBiasedCount[Ref]);
#else
    UNREFERENCED_PARAMETER(Ref);
#endif

    CXPLAT_FRE_ASSERT(Connection->RefCount < INT32_MAX);
    InterlockedIncrement(&Connection->RefCount);
}





#pragma warning(push)
#pragma warning(disable:6014)
_IRQL_requires_max_(DISPATCH_LEVEL)
QUIC_INLINE
void
QuicConnRelease(
    _In_ __drv_freesMem(Mem) QUIC_CONNECTION* Connection,
    _In_ QUIC_CONNECTION_REF Ref
    )
{
    QuicConnValidate(Connection);

#if DEBUG
    CXPLAT_TEL_ASSERT(!CxPlatRefDecrement(&Connection->RefTypeBiasedCount[Ref]));
#else
    UNREFERENCED_PARAMETER(Ref);
#endif

    CXPLAT_FRE_ASSERT(Connection->RefCount > 0);
    if (InterlockedDecrement(&Connection->RefCount) == 0) {
        if (Ref == QUIC_CONN_REF_LOOKUP_RESULT) {





            CXPLAT_DBG_ASSERT(Connection->Worker != NULL);
            QuicWorkerQueueConnection(Connection->Worker, Connection);
        } else {
#if DEBUG
            for (uint32_t i = 0; i < QUIC_CONN_REF_COUNT; i++) {
                CXPLAT_DBG_ASSERT(Connection->RefTypeBiasedCount[i] == 1);
            }
#endif
            QuicConnFree(Connection);
        }
    }
}
#pragma warning(pop)




_IRQL_requires_max_(DISPATCH_LEVEL)
_Must_inspect_result_
BOOLEAN
QuicConnRegister(
    _Inout_ QUIC_CONNECTION* Connection,
    _Inout_ QUIC_REGISTRATION* Registration
    );




_IRQL_requires_max_(DISPATCH_LEVEL)
void
QuicConnUnregister(
    _Inout_ QUIC_CONNECTION* Connection
    );




_IRQL_requires_max_(DISPATCH_LEVEL)
void
QuicConnQueueTraceRundown(
    _In_ QUIC_CONNECTION* Connection
    );




_IRQL_requires_max_(PASSIVE_LEVEL)
QUIC_STATUS
QuicConnIndicateEvent(
    _In_ QUIC_CONNECTION* Connection,
    _Inout_ QUIC_CONNECTION_EVENT* Event
    );






_IRQL_requires_max_(PASSIVE_LEVEL)
BOOLEAN
QuicConnDrainOperations(
    _In_ QUIC_CONNECTION* Connection,
    _Inout_ BOOLEAN* StillHasPriorityWork
    );





_IRQL_requires_max_(DISPATCH_LEVEL)
void
QuicConnQueueOper(
    _In_ QUIC_CONNECTION* Connection,
    _In_ QUIC_OPERATION* Oper
    );

_IRQL_requires_max_(DISPATCH_LEVEL)
void
QuicConnQueuePriorityOper(
    _In_ QUIC_CONNECTION* Connection,
    _In_ QUIC_OPERATION* Oper
    );

_IRQL_requires_max_(DISPATCH_LEVEL)
void
QuicConnQueueHighestPriorityOper(
    _In_ QUIC_CONNECTION* Connection,
    _In_ QUIC_OPERATION* Oper
    );




_IRQL_requires_max_(PASSIVE_LEVEL)
QUIC_STATUS
QuicConnStart(
    _In_ QUIC_CONNECTION* Connection,
    _In_ QUIC_CONFIGURATION* Configuration,
    _In_ QUIC_ADDRESS_FAMILY Family,
    _In_opt_z_ const char* ServerName,
    _In_ uint16_t ServerPort,
    _In_ QUIC_CONN_START_FLAGS StartFlags
    );





_IRQL_requires_max_(PASSIVE_LEVEL)
QUIC_STATUS
QuicConnExportKeyingMaterial(
    _In_ QUIC_CONNECTION* Connection,
    _In_ const QUIC_KEYING_MATERIAL_CONFIG* Config,
    _Out_writes_bytes_(Config->OutputLength)
        uint8_t* Output
    );




_IRQL_requires_max_(PASSIVE_LEVEL)
QUIC_CID_HASH_ENTRY*
QuicConnGenerateNewSourceCid(
    _In_ QUIC_CONNECTION* Connection,
    _In_ BOOLEAN IsInitial
    );




_IRQL_requires_max_(PASSIVE_LEVEL)
void
QuicConnGenerateNewSourceCids(
    _In_ QUIC_CONNECTION* Connection,
    _In_ BOOLEAN ReplaceExistingCids
    );




_IRQL_requires_max_(PASSIVE_LEVEL)
QUIC_CID_LIST_ENTRY*
QuicConnGetUnusedDestCid(
    _In_ const QUIC_CONNECTION* Connection
    );




_IRQL_requires_max_(PASSIVE_LEVEL)
void
QuicConnRetireCid(
    _In_ QUIC_CONNECTION* Connection,
    _In_ QUIC_CID_LIST_ENTRY* DestCid
    );




_IRQL_requires_max_(PASSIVE_LEVEL)
BOOLEAN
QuicConnRetireCurrentDestCid(
    _In_ QUIC_CONNECTION* Connection,
    _In_ QUIC_PATH* Path
    );




_IRQL_requires_max_(DISPATCH_LEVEL)
_Success_(return != NULL)
QUIC_INLINE
QUIC_CID_HASH_ENTRY*
QuicConnGetSourceCidFromSeq(
    _In_ QUIC_CONNECTION* Connection,
    _In_ QUIC_VAR_INT SequenceNumber,
    _In_ BOOLEAN RemoveFromList,
    _Out_ BOOLEAN* IsLastCid
    )
{
    for (CXPLAT_SLIST_ENTRY** Entry = &Connection->SourceCids.Next;
            *Entry != NULL;
            Entry = &(*Entry)->Next) {
        QUIC_CID_HASH_ENTRY* SourceCid =
            CXPLAT_CONTAINING_RECORD(
                *Entry,
                QUIC_CID_HASH_ENTRY,
                Link);
        if (SourceCid->CID.SequenceNumber == SequenceNumber) {
            if (RemoveFromList) {
                QuicBindingRemoveSourceConnectionID(
                    QuicPathGetActive(&Connection->Paths)->Binding,
                    SourceCid,
                    Entry);
                QuicTraceEvent(
                    ConnSourceCidRemoved,
                    "[conn][%p] (SeqNum=%llu) Removed Source CID: %!CID!",
                    Connection,
                    SourceCid->CID.SequenceNumber,
                    CASTED_CLOG_BYTEARRAY(SourceCid->CID.Length, SourceCid->CID.Data));
            }
            *IsLastCid = Connection->SourceCids.Next == NULL;
            return SourceCid;
        }
    }
    return NULL;
}




_IRQL_requires_max_(DISPATCH_LEVEL)
QUIC_INLINE
QUIC_CID_HASH_ENTRY*
QuicConnGetSourceCidFromBuf(
    _In_ QUIC_CONNECTION* Connection,
    _In_ uint8_t CidLength,
    _In_reads_(CidLength)
        const uint8_t* CidBuffer
    )
{
    for (CXPLAT_SLIST_ENTRY* Entry = Connection->SourceCids.Next;
            Entry != NULL;
            Entry = Entry->Next) {
        QUIC_CID_HASH_ENTRY* SourceCid =
            CXPLAT_CONTAINING_RECORD(
                Entry,
                QUIC_CID_HASH_ENTRY,
                Link);
        if (CidLength == SourceCid->CID.Length &&
            memcmp(CidBuffer, SourceCid->CID.Data, CidLength) == 0) {
            return SourceCid;
        }
    }
    return NULL;
}




_IRQL_requires_max_(DISPATCH_LEVEL)
QUIC_INLINE
QUIC_CID_LIST_ENTRY*
QuicConnGetDestCidFromSeq(
    _In_ QUIC_CONNECTION* Connection,
    _In_ QUIC_VAR_INT SequenceNumber,
    _In_ BOOLEAN RemoveFromList
    )
{
    for (CXPLAT_LIST_ENTRY* Entry = Connection->DestCids.Flink;
            Entry != &Connection->DestCids;
            Entry = Entry->Flink) {
        QUIC_CID_LIST_ENTRY* DestCid =
            CXPLAT_CONTAINING_RECORD(
                Entry,
                QUIC_CID_LIST_ENTRY,
                Link);
        if (DestCid->CID.SequenceNumber == SequenceNumber) {
            if (RemoveFromList) {
                CxPlatListEntryRemove(Entry);
            }
            return DestCid;
        }
    }
    return NULL;
}





_IRQL_requires_max_(DISPATCH_LEVEL)
QUIC_INLINE
QUIC_CID_LIST_ENTRY*
QuicConnGetRetiredDestCidFromSeq(
    _In_ QUIC_CONNECTION* Connection,
    _In_ QUIC_VAR_INT SequenceNumber,
    _In_ BOOLEAN RemoveFromList
    )
{
    for (CXPLAT_LIST_ENTRY* Entry = Connection->DestCidsPendingDeletion.Flink;
            Entry != &Connection->DestCidsPendingDeletion;
            Entry = Entry->Flink) {
        QUIC_CID_LIST_ENTRY* DestCid =
            CXPLAT_CONTAINING_RECORD(
                Entry,
                QUIC_CID_LIST_ENTRY,
                Link);
        if (DestCid->CID.SequenceNumber == SequenceNumber) {
            if (RemoveFromList) {
                CxPlatListEntryRemove(Entry);
            }
            return DestCid;
        }
    }
    return NULL;
}




_IRQL_requires_max_(PASSIVE_LEVEL)
void
QuicConnUpdateRtt(
    _In_ QUIC_CONNECTION* Connection,
    _In_ QUIC_PATH* Path,
    _In_ uint64_t LatestRtt,
    _In_ uint64_t OurSendTimestamp,
    _In_ uint64_t PeerSendTimestamp
    );




_IRQL_requires_max_(PASSIVE_LEVEL)
void
QuicConnTimerSetEx(
    _Inout_ QUIC_CONNECTION* Connection,
    _In_ QUIC_CONN_TIMER_TYPE Type,
    _In_ uint64_t DelayUs,
    _In_ uint64_t TimeNow
    );

_IRQL_requires_max_(PASSIVE_LEVEL)
QUIC_INLINE
void
QuicConnTimerSet(
    _Inout_ QUIC_CONNECTION* Connection,
    _In_ QUIC_CONN_TIMER_TYPE Type,
    _In_ uint64_t DelayUs
    )
{
    const uint64_t TimeNow = CxPlatTimeUs64();
    QuicConnTimerSetEx(Connection, Type, DelayUs, TimeNow);
}




_IRQL_requires_max_(PASSIVE_LEVEL)
void
QuicConnTimerCancel(
    _Inout_ QUIC_CONNECTION* Connection,
    _In_ QUIC_CONN_TIMER_TYPE Type
    );




_IRQL_requires_max_(PASSIVE_LEVEL)
void
QuicConnTimerExpired(
    _Inout_ QUIC_CONNECTION* Connection,
    _In_ uint64_t TimeNow
    );





_IRQL_requires_max_(PASSIVE_LEVEL)
void
QuicConnPathValidationTimerUpdate(
    _In_ QUIC_CONNECTION* Connection
    );

_IRQL_requires_max_(PASSIVE_LEVEL)
QUIC_INLINE
uint64_t
QuicConnGetAckDelay(
    _In_ const QUIC_CONNECTION* Connection
    )
{
    if (Connection->Settings.MaxAckDelayMs &&
        (MsQuicLib.ExecutionConfig == NULL ||
         Connection->Settings.MaxAckDelayMs > US_TO_MS(MsQuicLib.ExecutionConfig->PollingIdleTimeoutUs))) {





        return (uint64_t)Connection->Settings.MaxAckDelayMs + (uint64_t)MsQuicLib.TimerResolutionMs;
    }
    return (uint64_t)Connection->Settings.MaxAckDelayMs;
}

_IRQL_requires_max_(PASSIVE_LEVEL)
QUIC_INLINE
void
QuicConnUpdateQueueDelay(
    _In_ QUIC_CONNECTION* Connection,
    _In_ uint32_t TimeInQueueUs
    )
{
    Connection->Stats.Schedule.QueueDelayAvgUs =
        (7 * Connection->Stats.Schedule.QueueDelayAvgUs + TimeInQueueUs) / 8;
    if (TimeInQueueUs > Connection->Stats.Schedule.QueueDelayMaxUs) {
        Connection->Stats.Schedule.QueueDelayMaxUs = TimeInQueueUs;
    }
}




_IRQL_requires_max_(PASSIVE_LEVEL)
void
QuicConnOnQuicVersionSet(
    _In_ QUIC_CONNECTION* Connection
    );




_IRQL_requires_max_(PASSIVE_LEVEL)
void
QuicConnOnLocalAddressChanged(
    _In_ QUIC_CONNECTION* Connection
    );

_IRQL_requires_max_(PASSIVE_LEVEL)
QUIC_STATUS
QuicConnGenerateLocalTransportParameters(
    _In_ QUIC_CONNECTION* Connection,
    _Out_ QUIC_TRANSPORT_PARAMETERS* LocalTP
    );




_IRQL_requires_max_(PASSIVE_LEVEL)
void
QuicConnRestart(
    _In_ QUIC_CONNECTION* Connection,
    _In_ BOOLEAN CompleteReset
    );





_IRQL_requires_max_(PASSIVE_LEVEL)
QUIC_STATUS
QuicConnProcessPeerTransportParameters(
    _In_ QUIC_CONNECTION* Connection,
    _In_ BOOLEAN FromResumptionTicket
    );




_IRQL_requires_max_(PASSIVE_LEVEL)
QUIC_STATUS
QuicConnSetConfiguration(
    _In_ QUIC_CONNECTION* Connection,
    _In_ QUIC_CONFIGURATION* Configuration
    );







_IRQL_requires_max_(PASSIVE_LEVEL)
void
QuicConnCleanupServerResumptionState(
    _In_ QUIC_CONNECTION* Connection
    );




_IRQL_requires_max_(PASSIVE_LEVEL)
void
QuicConnDiscardDeferred0Rtt(
    _In_ QUIC_CONNECTION* Connection
    );




_IRQL_requires_max_(PASSIVE_LEVEL)
void
QuicConnFlushDeferred(
    _In_ QUIC_CONNECTION* Connection
    );




_IRQL_requires_max_(PASSIVE_LEVEL)
void
QuicConnCloseLocally(
    _In_ QUIC_CONNECTION* Connection,
    _In_ uint32_t Flags,
    _In_ uint64_t ErrorCode,
    _In_opt_z_ const char* ErrorMsg
    );




_IRQL_requires_max_(PASSIVE_LEVEL)
QUIC_INLINE
void
QuicConnTransportError(
    _In_ QUIC_CONNECTION* Connection,
    _In_ uint64_t ErrorCode
    )
{
    QuicConnCloseLocally(Connection, QUIC_CLOSE_INTERNAL, ErrorCode, NULL);
}





_IRQL_requires_max_(PASSIVE_LEVEL)
QUIC_INLINE
void
QuicConnFatalError(
    _In_ QUIC_CONNECTION* Connection,
    _In_ QUIC_STATUS Status,
    _In_opt_z_ const char* ErrorMsg
    )
{
    QuicConnCloseLocally(
        Connection,
        QUIC_CLOSE_INTERNAL | QUIC_CLOSE_QUIC_STATUS,
        (uint64_t)Status,
        ErrorMsg);
}





_IRQL_requires_max_(PASSIVE_LEVEL)
QUIC_INLINE
void
QuicConnSilentlyAbort(
    _In_ QUIC_CONNECTION* Connection
    )
{
    QuicConnCloseLocally(
        Connection,
        QUIC_CLOSE_INTERNAL | QUIC_CLOSE_QUIC_STATUS | QUIC_CLOSE_SILENT,
        (uint64_t)QUIC_STATUS_ABORTED,
        NULL);
}




_IRQL_requires_max_(PASSIVE_LEVEL)
void
QuicConnResetIdleTimeout(
    _In_ QUIC_CONNECTION* Connection
    );




_IRQL_requires_max_(DISPATCH_LEVEL)
void
QuicConnQueueRecvPackets(
    _In_ QUIC_CONNECTION* Connection,
    _In_ QUIC_RX_PACKET* Packets,
    _In_ uint32_t PacketChainLength,
    _In_ uint32_t PacketChainByteLength
    );




_IRQL_requires_max_(DISPATCH_LEVEL)
void
QuicConnQueueUnreachable(
    _In_ QUIC_CONNECTION* Connection,
    _In_ const QUIC_ADDR* RemoteAddress
    );




_IRQL_requires_max_(DISPATCH_LEVEL)
_Function_class_(CXPLAT_ROUTE_RESOLUTION_CALLBACK)
void
QuicConnQueueRouteCompletion(
    _Inout_ void* Context,
    _When_(Succeeded == FALSE, _Reserved_)
    _When_(Succeeded == TRUE, _In_reads_bytes_(6))
        const uint8_t* PhysicalAddress,
    _In_ uint32_t PathId,
    _In_ BOOLEAN Succeeded
    );




_IRQL_requires_max_(PASSIVE_LEVEL)
void
QuicConnUpdatePeerPacketTolerance(
    _In_ QUIC_CONNECTION* Connection,
    _In_ uint8_t NewPacketTolerance
    );




_IRQL_requires_max_(PASSIVE_LEVEL)
QUIC_STATUS
QuicConnParamSet(
    _In_ QUIC_CONNECTION* Connection,
    _In_ uint32_t Param,
    _In_ uint32_t BufferLength,
    _In_reads_bytes_(BufferLength)
        const void* Buffer
    );




_IRQL_requires_max_(PASSIVE_LEVEL)
QUIC_STATUS
QuicConnParamGet(
    _In_ QUIC_CONNECTION* Connection,
    _In_ uint32_t Param,
    _Inout_ uint32_t* BufferLength,
    _Out_writes_bytes_opt_(*BufferLength)
        void* Buffer
    );




_IRQL_requires_max_(DISPATCH_LEVEL)
QUIC_INLINE
uint16_t
QuicConnGetMaxMtuForPath(
    _In_ QUIC_CONNECTION* Connection,
    _In_ QUIC_PATH* Path
    )
{





    uint16_t LocalMtu = Path->LocalMtu;
    if (LocalMtu == 0) {
        LocalMtu = CxPlatSocketGetLocalMtu(Path->Binding->Socket, &Path->Route);
        Path->LocalMtu = LocalMtu;
    }
    uint16_t RemoteMtu = 0xFFFF;
    if ((Connection->PeerTransportParams.Flags & QUIC_TP_FLAG_MAX_UDP_PAYLOAD_SIZE)) {
        RemoteMtu =
            PacketSizeFromUdpPayloadSize(
                QuicAddrGetFamily(&Path->Route.RemoteAddress),
                (uint16_t)Connection->PeerTransportParams.MaxUdpPayloadSize);
    }
    uint16_t SettingsMtu = Connection->Settings.MaximumMtu;
    return CXPLAT_MIN(CXPLAT_MIN(LocalMtu, RemoteMtu), SettingsMtu);
}





_IRQL_requires_max_(PASSIVE_LEVEL)
QUIC_INLINE
void
QuicMtuDiscoveryCheckSearchCompleteTimeout(
    _In_ QUIC_CONNECTION* Connection,
    _In_ uint64_t TimeNow
    )
{
    QUIC_PATH_SET* PathSet = &Connection->Paths;
    uint64_t TimeoutTime = Connection->Settings.MtuDiscoverySearchCompleteTimeoutUs;
    for (uint8_t i = 0; i < PathSet->Count; i++) {




        QUIC_PATH* Path = &PathSet->Paths[i];
        if (!Path->IsActive || !Path->MtuDiscovery.IsSearchComplete) {
            continue;
        }
        if (CxPlatTimeDiff64(
                Path->MtuDiscovery.SearchCompleteEnterTimeUs,
                TimeNow) >= TimeoutTime) {
            QuicMtuDiscoveryMoveToSearching(&Path->MtuDiscovery, Connection);
        }
    }
}

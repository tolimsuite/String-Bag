#ifdef QUIC_CLOG
#include "stream.h.clog.h"
#endif

#if defined(__cplusplus)
extern "C" {
#endif

typedef struct QUIC_CONNECTION QUIC_CONNECTION;










#define NUMBER_OF_STREAM_TYPES          4

#define STREAM_ID_MASK                  0b11

#define STREAM_ID_FLAG_IS_CLIENT        0b00
#define STREAM_ID_FLAG_IS_SERVER        0b01

#define STREAM_ID_FLAG_IS_BI_DIR        0b00
#define STREAM_ID_FLAG_IS_UNI_DIR       0b10

#define STREAM_ID_IS_CLIENT(ID)         ((ID & 1) == 0)
#define STREAM_ID_IS_SERVER(ID)         ((ID & 1) == 1)

#define STREAM_ID_IS_BI_DIR(ID)         ((ID & 2) == 0)
#define STREAM_ID_IS_UNI_DIR(ID)        ((ID & 2) == 2)

#define QUIC_STREAM_SHUTDOWN_SILENT         0x8000


#define QUIC_STREAM_EVENT_RECEIVE_TLS_INIT     0xff




#define QUIC_SEND_FLAG_BUFFERED     ((QUIC_SEND_FLAGS)0x80000000)

#define QUIC_SEND_FLAGS_INTERNAL \
( \
    QUIC_SEND_FLAG_BUFFERED \
)

#define QUIC_STREAM_PRIORITY_DEFAULT 0x7FFF




typedef struct QUIC_SEND_REQUEST {




    struct QUIC_SEND_REQUEST* Next;




    _Field_size_bytes_(BufferCount)
    const QUIC_BUFFER* Buffers;




    uint32_t BufferCount;




    QUIC_SEND_FLAGS Flags;




    uint64_t StreamOffset;




    uint64_t TotalLength;




    QUIC_BUFFER InternalBuffer;




    void* ClientContext;

} QUIC_SEND_REQUEST;





typedef union QUIC_STREAM_FLAGS {
    uint64_t AllFlags;
    struct {
        BOOLEAN Allocated               : 1;
        BOOLEAN Initialized             : 1;
        BOOLEAN Started                 : 1;
        BOOLEAN StartedIndicated        : 1;
        BOOLEAN PeerStreamStartEventActive : 1;
        BOOLEAN Unidirectional          : 1;
        BOOLEAN Opened0Rtt              : 1;
        BOOLEAN IndicatePeerAccepted    : 1;

        BOOLEAN SendOpen                : 1;
        BOOLEAN SendOpenAcked           : 1;

        BOOLEAN LocalNotAllowed         : 1;
        BOOLEAN LocalCloseFin           : 1;
        BOOLEAN LocalCloseReset         : 1;
        BOOLEAN LocalCloseResetReliable : 1;
        BOOLEAN LocalCloseResetReliableAcked : 1;
        BOOLEAN RemoteCloseResetReliable : 1;
        BOOLEAN ReceivedStopSending     : 1;
        BOOLEAN LocalCloseAcked         : 1;
        BOOLEAN FinAcked                : 1;
        BOOLEAN InRecovery              : 1;


        BOOLEAN RemoteNotAllowed        : 1;
        BOOLEAN RemoteCloseFin          : 1;
        BOOLEAN RemoteCloseReset        : 1;
        BOOLEAN SentStopSending         : 1;
        BOOLEAN RemoteCloseAcked        : 1;

        BOOLEAN SendEnabled             : 1;
        BOOLEAN ReceiveEnabled          : 1;
        BOOLEAN ReceiveMultiple         : 1;
        BOOLEAN UseAppOwnedRecvBuffers  : 1;
        BOOLEAN ReceiveFlushQueued      : 1;
        BOOLEAN ReceiveDataPending      : 1;
        BOOLEAN SendDelayed             : 1;
        BOOLEAN CancelOnLoss            : 1;


        BOOLEAN HandleSendShutdown      : 1;
        BOOLEAN HandleShutdown          : 1;
        BOOLEAN HandleClosed            : 1;

        BOOLEAN ShutdownComplete        : 1;
        BOOLEAN Uninitialized           : 1;
        BOOLEAN Freed                   : 1;

        BOOLEAN InStreamTable           : 1;
        BOOLEAN InWaitingList           : 1;
        BOOLEAN DelayIdFcUpdate         : 1;
    };
} QUIC_STREAM_FLAGS;

CXPLAT_STATIC_ASSERT(
    sizeof(QUIC_STREAM_FLAGS) == sizeof(uint64_t),
    "QUIC_STREAM_FLAGS AllFlags size is mismatched.");

typedef enum QUIC_STREAM_SEND_STATE {
    QUIC_STREAM_SEND_DISABLED,
    QUIC_STREAM_SEND_STARTED,
    QUIC_STREAM_SEND_RESET,
    QUIC_STREAM_SEND_RESET_ACKED,
    QUIC_STREAM_SEND_FIN,
    QUIC_STREAM_SEND_FIN_ACKED,
    QUIC_STREAM_SEND_RELIABLE_RESET,
    QUIC_STREAM_SEND_RELIABLE_RESET_ACKED
} QUIC_STREAM_SEND_STATE;

typedef enum QUIC_STREAM_RECV_STATE {
    QUIC_STREAM_RECV_DISABLED,
    QUIC_STREAM_RECV_STARTED,
    QUIC_STREAM_RECV_PAUSED,
    QUIC_STREAM_RECV_STOPPED,
    QUIC_STREAM_RECV_RESET,
    QUIC_STREAM_RECV_FIN,
    QUIC_STREAM_RECV_RELIABLE_RESET
} QUIC_STREAM_RECV_STATE;




typedef enum QUIC_STREAM_REF {

    QUIC_STREAM_REF_APP,
    QUIC_STREAM_REF_STREAM_SET,
    QUIC_STREAM_REF_SEND,
    QUIC_STREAM_REF_SEND_PACKET,
    QUIC_STREAM_REF_LOOKUP,
    QUIC_STREAM_REF_OPERATION,

    QUIC_STREAM_REF_COUNT

} QUIC_STREAM_REF;




typedef struct QUIC_STREAM {

#ifdef __cplusplus
    struct QUIC_HANDLE _;
#else
    struct QUIC_HANDLE;
#endif




    CXPLAT_REF_COUNT RefCount;

#if DEBUG





    CXPLAT_REF_COUNT RefTypeBiasedCount[QUIC_STREAM_REF_COUNT];
#endif





    uint32_t OutstandingSentMetadata;




    union {



        CXPLAT_HASHTABLE_ENTRY TableEntry;





        CXPLAT_LIST_ENTRY WaitingLink;




        CXPLAT_LIST_ENTRY ClosedLink;
    };




    CXPLAT_LIST_ENTRY SendLink;

#if DEBUG



    CXPLAT_LIST_ENTRY AllStreamsLink;




    CXPLAT_LIST_ENTRY DbgObjectLink;
#endif




    QUIC_CONNECTION* Connection;




    uint64_t ID;




    QUIC_STREAM_FLAGS Flags;





    uint16_t SendFlags;




    uint8_t OutFlowBlockedReasons;










    CXPLAT_DISPATCH_LOCK ApiSendRequestLock;
    QUIC_SEND_REQUEST* ApiSendRequests;




    QUIC_SEND_REQUEST* SendRequests;
    QUIC_SEND_REQUEST** SendRequestsTail;




    QUIC_SEND_REQUEST* SendBookmark;




    QUIC_SEND_REQUEST* SendBufferBookmark;




    uint64_t QueuedSendOffset;





    uint64_t Queued0Rtt;
    uint64_t Sent0Rtt;




    uint64_t MaxAllowedSendOffset;




    uint32_t SendWindow;




    uint64_t LastIdealSendBuffer;




    uint64_t MaxSentLength;





    uint64_t UnAckedOffset;




    uint64_t NextSendOffset;




    uint64_t RecoveryNextOffset;
    uint64_t RecoveryEndOffset;




    uint64_t ReliableOffsetSend;

    #define RECOV_WINDOW_OPEN(S) ((S)->RecoveryNextOffset < (S)->RecoveryEndOffset)




    QUIC_VAR_INT SendShutdownErrorCode;




    QUIC_RANGE SparseAckRanges;





    uint16_t SendPriority;











    uint64_t MaxAllowedRecvOffset;




    uint64_t RecvWindowBytesDelivered;




    uint64_t RecvWindowLastUpdate;




    QUIC_RECV_BUFFER RecvBuffer;




    uint64_t RecvMax0RttLength;




    uint64_t RecvMaxLength;




    uint64_t RecvPendingLength;









    volatile uint64_t RecvCompletionLength;




    QUIC_VAR_INT RecvShutdownErrorCode;




    QUIC_STREAM_CALLBACK_HANDLER ClientCallbackHandler;




    QUIC_OPERATION* ReceiveCompleteOperation;
    QUIC_OPERATION ReceiveCompleteOperationStorage;
    QUIC_API_CONTEXT ReceiveCompleteApiCtxStorage;




    struct {
        QUIC_FLOW_BLOCKED_TIMING_TRACKER StreamIdFlowControl;
        QUIC_FLOW_BLOCKED_TIMING_TRACKER FlowControl;
        QUIC_FLOW_BLOCKED_TIMING_TRACKER App;
        uint64_t CachedConnSchedulingUs;
        uint64_t CachedConnPacingUs;
        uint64_t CachedConnAmplificationProtUs;
        uint64_t CachedConnCongestionControlUs;
        uint64_t CachedConnFlowControlUs;
    } BlockedTimings;
} QUIC_STREAM;




#define QUIC_STREAM_RECV_COMPLETION_LENGTH_RECEIVE_CALL_ACTIVE_FLAG 0x8000000000000000



#define QUIC_STREAM_RECV_COMPLETION_LENGTH_CANARY_BIT               0x4000000000000000

QUIC_INLINE
QUIC_STREAM_SEND_STATE
QuicStreamSendGetState(
    _In_ const QUIC_STREAM* Stream
    )
{
    if (Stream->Flags.LocalNotAllowed) {
        return QUIC_STREAM_SEND_DISABLED;
    } else if (Stream->Flags.LocalCloseResetReliable) {
        if (Stream->Flags.LocalCloseResetReliableAcked) {
            return QUIC_STREAM_SEND_RELIABLE_RESET_ACKED;
        } else {
            return QUIC_STREAM_SEND_RELIABLE_RESET;
        }
    } else if (Stream->Flags.LocalCloseAcked) {
        if (Stream->Flags.FinAcked) {
            return QUIC_STREAM_SEND_FIN_ACKED;
        } else {
            return QUIC_STREAM_SEND_RESET_ACKED;
        }
    } else if (Stream->Flags.LocalCloseReset) {
        return QUIC_STREAM_SEND_RESET;
    } else if (Stream->Flags.LocalCloseFin) {
        return QUIC_STREAM_SEND_FIN;
    } else {
        return QUIC_STREAM_SEND_STARTED;
    }
}

QUIC_INLINE
QUIC_STREAM_RECV_STATE
QuicStreamRecvGetState(
    _In_ const QUIC_STREAM* Stream
    )
{
    if (Stream->Flags.RemoteNotAllowed) {
        return QUIC_STREAM_RECV_DISABLED;
    } else if (Stream->Flags.RemoteCloseReset) {
        return QUIC_STREAM_RECV_RESET;
    } else if (Stream->Flags.RemoteCloseResetReliable) {
        return QUIC_STREAM_RECV_RELIABLE_RESET;
    } else if (Stream->Flags.RemoteCloseFin) {
        return QUIC_STREAM_RECV_FIN;
    } else if (Stream->Flags.SentStopSending) {
        return QUIC_STREAM_RECV_STOPPED;
    } else if (!Stream->Flags.ReceiveEnabled) {
        return QUIC_STREAM_RECV_PAUSED;
    } else {
        return QUIC_STREAM_RECV_STARTED;
    }
}




BOOLEAN
QuicStreamCanSendNow(
    _In_ const QUIC_STREAM* Stream,
    _In_ BOOLEAN ZeroRtt
    );





BOOLEAN
QuicStreamAllowedByPeer(
    _In_ const QUIC_STREAM* Stream
    );

QUIC_INLINE
uint64_t
QuicStreamGetInitialMaxDataFromTP(
    _In_ uint64_t StreamID,
    _In_ BOOLEAN IsServer,
    _In_ const QUIC_TRANSPORT_PARAMETERS* const TransportParams
    )
{
    if (STREAM_ID_IS_UNI_DIR(StreamID)) {
        return TransportParams->InitialMaxStreamDataUni;
    } else if (IsServer) {
        if (STREAM_ID_IS_CLIENT(StreamID)) {
            return TransportParams->InitialMaxStreamDataBidiLocal;
        } else {
            return TransportParams->InitialMaxStreamDataBidiRemote;
        }
    } else {
        if (STREAM_ID_IS_CLIENT(StreamID)) {
            return TransportParams->InitialMaxStreamDataBidiRemote;
        } else {
            return TransportParams->InitialMaxStreamDataBidiLocal;
        }
    }
}




_IRQL_requires_max_(DISPATCH_LEVEL)
QUIC_STATUS
QuicStreamInitialize(
    _In_ QUIC_CONNECTION* Connection,
    _In_ BOOLEAN OpenedRemotely,
    _In_ QUIC_STREAM_OPEN_FLAGS Flags,
    _Outptr_ _At_(*Stream, __drv_allocatesMem(Mem))
        QUIC_STREAM** Stream
    );




_IRQL_requires_max_(DISPATCH_LEVEL)
void
QuicStreamFree(
    _In_ __drv_freesMem(Mem) QUIC_STREAM* Stream
    );





_IRQL_requires_max_(PASSIVE_LEVEL)
QUIC_STATUS
QuicStreamStart(
    _In_ QUIC_STREAM* Stream,
    _In_ QUIC_STREAM_START_FLAGS Flags,
    _In_ BOOLEAN IsRemoteStream
    );




_IRQL_requires_max_(PASSIVE_LEVEL)
void
QuicStreamClose(
    _In_ __drv_freesMem(Mem) QUIC_STREAM* Stream
    );




_IRQL_requires_max_(PASSIVE_LEVEL)
void
QuicStreamTraceRundown(
    _In_ QUIC_STREAM* Stream
    );




_IRQL_requires_max_(PASSIVE_LEVEL)
QUIC_STATUS
QuicStreamIndicateEvent(
    _In_ QUIC_STREAM* Stream,
    _Inout_ QUIC_STREAM_EVENT* Event
    );




_IRQL_requires_max_(PASSIVE_LEVEL)
void
QuicStreamIndicateStartComplete(
    _In_ QUIC_STREAM* Stream,
    _In_ QUIC_STATUS Status
    );




_IRQL_requires_max_(PASSIVE_LEVEL)
void
QuicStreamShutdown(
    _In_ QUIC_STREAM* Stream,
    _In_ QUIC_STREAM_SHUTDOWN_FLAGS Flags,
    _In_ QUIC_VAR_INT ErrorCode
    );





void
QuicStreamTryCompleteShutdown(
    _In_ QUIC_STREAM* Stream
    );




QUIC_STATUS
QuicStreamParamSet(
    _In_ QUIC_STREAM* Stream,
    _In_ uint32_t Param,
    _In_ uint32_t BufferLength,
    _In_reads_bytes_(BufferLength)
        const void* Buffer
    );




QUIC_STATUS
QuicStreamParamGet(
    _In_ QUIC_STREAM* Stream,
    _In_ uint32_t Param,
    _Inout_ uint32_t* BufferLength,
    _Out_writes_bytes_opt_(*BufferLength)
        void* Buffer
    );




_IRQL_requires_max_(DISPATCH_LEVEL)
QUIC_INLINE
void
QuicStreamAddRef(
    _In_ QUIC_STREAM* Stream,
    _In_ QUIC_STREAM_REF Ref
    )
{
    CXPLAT_DBG_ASSERT(Stream->Connection);
    CXPLAT_DBG_ASSERT(Stream->RefCount > 0);

#if DEBUG
    CxPlatRefIncrement(&Stream->RefTypeBiasedCount[Ref]);
#else
    UNREFERENCED_PARAMETER(Ref);
#endif

    CxPlatRefIncrement(&Stream->RefCount);
}




#pragma warning(push)
#pragma warning(disable:6014)
_IRQL_requires_max_(DISPATCH_LEVEL)
QUIC_INLINE
BOOLEAN
QuicStreamRelease(
    _In_ __drv_freesMem(Mem) QUIC_STREAM* Stream,
    _In_ QUIC_STREAM_REF Ref
    )
{
    CXPLAT_DBG_ASSERT(Stream->Connection);
    CXPLAT_TEL_ASSERT(Stream->RefCount > 0);

#if DEBUG
    CXPLAT_TEL_ASSERT(!CxPlatRefDecrement(&Stream->RefTypeBiasedCount[Ref]));
#else
    UNREFERENCED_PARAMETER(Ref);
#endif

    if (CxPlatRefDecrement(&Stream->RefCount)) {
#if DEBUG
        for (uint32_t i = 0; i < QUIC_STREAM_REF_COUNT; i++) {
            CXPLAT_TEL_ASSERT(Stream->RefTypeBiasedCount[i] == 1);
        }
#endif
        QuicStreamFree(Stream);
        return TRUE;
    }
    return FALSE;
}
#pragma warning(pop)





_IRQL_requires_max_(PASSIVE_LEVEL)
QUIC_INLINE
void
QuicStreamSentMetadataIncrement(
    _In_ QUIC_STREAM* Stream
    )
{
    if (++Stream->OutstandingSentMetadata == 1) {
        QuicStreamAddRef(Stream, QUIC_STREAM_REF_SEND_PACKET);
    }
    CXPLAT_DBG_ASSERT(Stream->OutstandingSentMetadata != 0);
}





_IRQL_requires_max_(PASSIVE_LEVEL)
QUIC_INLINE
void
QuicStreamSentMetadataDecrement(
    _In_ QUIC_STREAM* Stream
    )
{
    CXPLAT_DBG_ASSERT(Stream->OutstandingSentMetadata != 0);
    if (--Stream->OutstandingSentMetadata == 0) {
        QuicStreamRelease(Stream, QUIC_STREAM_REF_SEND_PACKET);
    }
}





QUIC_INLINE
BOOLEAN
QuicStreamAddOutFlowBlockedReason(
    _In_ QUIC_STREAM* Stream,
    _In_ QUIC_FLOW_BLOCK_REASON Reason
    )
{
    CXPLAT_DBG_ASSERT((Reason & QUIC_FLOW_BLOCKED_STREAM_ID_FLOW_CONTROL) == 0);
    CXPLAT_DBG_ASSERTMSG(
        (Reason & (Reason - 1)) == 0,
        "More than one reason is not allowed");
    if (!(Stream->OutFlowBlockedReasons & Reason)) {
        uint64_t Now = CxPlatTimeUs64();
        if (Reason & QUIC_FLOW_BLOCKED_STREAM_FLOW_CONTROL) {
            Stream->BlockedTimings.FlowControl.LastStartTimeUs = Now;
        }

        if (Reason & QUIC_FLOW_BLOCKED_APP) {
            Stream->BlockedTimings.App.LastStartTimeUs = Now;
        }

        Stream->OutFlowBlockedReasons |= Reason;
        QuicTraceEvent(
            StreamOutFlowBlocked,
            "[strm][%p] Send Blocked Flags: %hhu",
            Stream,
            Stream->OutFlowBlockedReasons);
        return TRUE;
    }
    return FALSE;
}

QUIC_INLINE
BOOLEAN
QuicStreamRemoveOutFlowBlockedReason(
    _In_ QUIC_STREAM* Stream,
    _In_ QUIC_FLOW_BLOCK_REASON Reason
    )
{
    if ((Stream->OutFlowBlockedReasons & Reason)) {
        uint64_t Now = CxPlatTimeUs64();
        if ((Stream->OutFlowBlockedReasons & QUIC_FLOW_BLOCKED_STREAM_FLOW_CONTROL) &&
            (Reason & QUIC_FLOW_BLOCKED_STREAM_FLOW_CONTROL)) {
            Stream->BlockedTimings.FlowControl.CumulativeTimeUs +=
                CxPlatTimeDiff64(
                    Stream->BlockedTimings.FlowControl.LastStartTimeUs, Now);
            Stream->BlockedTimings.FlowControl.LastStartTimeUs = 0;
        }

        if ((Stream->OutFlowBlockedReasons & QUIC_FLOW_BLOCKED_APP) &&
            (Reason & QUIC_FLOW_BLOCKED_APP)) {
            Stream->BlockedTimings.App.CumulativeTimeUs +=
                CxPlatTimeDiff64(
                    Stream->BlockedTimings.App.LastStartTimeUs, Now);
            Stream->BlockedTimings.App.LastStartTimeUs = 0;
        }

        if ((Stream->OutFlowBlockedReasons & QUIC_FLOW_BLOCKED_STREAM_ID_FLOW_CONTROL) &&
            (Reason & QUIC_FLOW_BLOCKED_STREAM_ID_FLOW_CONTROL)) {
            Stream->BlockedTimings.StreamIdFlowControl.CumulativeTimeUs +=
                CxPlatTimeDiff64(
                    Stream->BlockedTimings.StreamIdFlowControl.LastStartTimeUs, Now);
            Stream->BlockedTimings.StreamIdFlowControl.LastStartTimeUs = 0;
        }

        Stream->OutFlowBlockedReasons &= ~Reason;
        QuicTraceEvent(
            StreamOutFlowBlocked,
            "[strm][%p] Send Blocked Flags: %hhu",
            Stream,
            Stream->OutFlowBlockedReasons);
        return TRUE;
    }
    return FALSE;
}




_IRQL_requires_max_(PASSIVE_LEVEL)
void
QuicStreamSendShutdown(
    _In_ QUIC_STREAM* Stream,
    _In_ BOOLEAN Graceful,
    _In_ BOOLEAN Silent,
    _In_ BOOLEAN DelaySend,
    _In_ QUIC_VAR_INT ErrorCode
    );




_IRQL_requires_max_(PASSIVE_LEVEL)
void
QuicStreamIndicateSendShutdownComplete(
    _In_ QUIC_STREAM* Stream,
    _In_ BOOLEAN GracefulShutdown
    );




_IRQL_requires_max_(PASSIVE_LEVEL)
void
QuicStreamSendFlush(
    _In_ QUIC_STREAM* Stream
    );




_IRQL_requires_max_(PASSIVE_LEVEL)
QUIC_STATUS
QuicStreamSendBufferRequest(
    _Inout_ QUIC_STREAM* Stream,
    _Inout_ QUIC_SEND_REQUEST* Req
    );






_IRQL_requires_max_(PASSIVE_LEVEL)
BOOLEAN
QuicStreamSendWrite(
    _In_ QUIC_STREAM* Stream,
    _Inout_ QUIC_PACKET_BUILDER* Builder
    );





_IRQL_requires_max_(PASSIVE_LEVEL)
BOOLEAN
QuicStreamOnLoss(
    _In_ QUIC_STREAM* Stream,
    _In_ QUIC_SENT_FRAME_METADATA* FrameMetadata
    );




_IRQL_requires_max_(PASSIVE_LEVEL)
void
QuicStreamOnAck(
    _In_ QUIC_STREAM* Stream,
    _In_ QUIC_SEND_PACKET_FLAGS PacketFlags,
    _In_ QUIC_SENT_FRAME_METADATA* FrameMetadata
    );




_IRQL_requires_max_(PASSIVE_LEVEL)
void
QuicStreamOnResetAck(
    _In_ QUIC_STREAM* Stream
    );




_IRQL_requires_max_(PASSIVE_LEVEL)
void
QuicStreamOnResetReliableAck(
    _In_ QUIC_STREAM* Stream
    );




_IRQL_requires_max_(PASSIVE_LEVEL)
void
QuicStreamCancelRequests(
    _In_ QUIC_STREAM* Stream
    );




_IRQL_requires_max_(PASSIVE_LEVEL)
void
QuicStreamSendDumpState(
    _In_ QUIC_STREAM* Stream
    );








_IRQL_requires_max_(PASSIVE_LEVEL)
void
QuicStreamRecvShutdown(
    _In_ QUIC_STREAM* Stream,
    _In_ BOOLEAN Silent,
    _In_ QUIC_VAR_INT ErrorCode
    );




_IRQL_requires_max_(PASSIVE_LEVEL)
void
QuicStreamReceiveCompletePending(
    _In_ QUIC_STREAM* Stream
    );




_IRQL_requires_max_(PASSIVE_LEVEL)
QUIC_STATUS
QuicStreamRecv(
    _In_ QUIC_STREAM* Stream,
    _In_ QUIC_RX_PACKET* Packet,
    _In_ QUIC_FRAME_TYPE FrameType,
    _In_ uint16_t BufferLength,
    _In_reads_bytes_(BufferLength)
        const uint8_t * const Buffer,
    _Inout_ uint16_t* Offset,
    _Inout_ BOOLEAN* UpdatedFlowControl
    );




_IRQL_requires_max_(PASSIVE_LEVEL)
void
QuicStreamRecvFlush(
    _In_ QUIC_STREAM* Stream
    );




_IRQL_requires_max_(PASSIVE_LEVEL)
QUIC_STATUS
QuicStreamRecvSetEnabledState(
    _In_ QUIC_STREAM* Stream,
    _In_ BOOLEAN NewRecvEnabled
    );




_IRQL_requires_max_(DISPATCH_LEVEL)
void
QuicStreamSwitchToAppOwnedBuffers(
    _In_ QUIC_STREAM *Stream
    );





_IRQL_requires_max_(DISPATCH_LEVEL)
QUIC_STATUS
QuicStreamProvideRecvBuffers(
    _In_ QUIC_STREAM* Stream,
    _Inout_ CXPLAT_LIST_ENTRY*  Chunks
    );







_IRQL_requires_max_(DISPATCH_LEVEL)
void
QuicStreamNotifyReceiveBufferNeeded(
    _In_ QUIC_STREAM* Stream,
    _In_ uint64_t BufferLengthNeeded
    );

#if defined(__cplusplus)
}
#endif

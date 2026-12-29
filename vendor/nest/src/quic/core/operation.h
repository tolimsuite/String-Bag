#ifdef QUIC_CLOG
#include "operation.h.clog.h"
#endif

typedef struct QUIC_SEND_REQUEST QUIC_SEND_REQUEST;




typedef enum QUIC_SCHEDULE_STATE {
    QUIC_SCHEDULE_IDLE,
    QUIC_SCHEDULE_QUEUED,
    QUIC_SCHEDULE_PROCESSING

} QUIC_SCHEDULE_STATE;

typedef enum QUIC_OPERATION_TYPE {
    QUIC_OPER_TYPE_API_CALL,
    QUIC_OPER_TYPE_FLUSH_RECV,
    QUIC_OPER_TYPE_UNREACHABLE,
    QUIC_OPER_TYPE_FLUSH_STREAM_RECV,
    QUIC_OPER_TYPE_FLUSH_SEND,
    QUIC_OPER_TYPE_DEPRECATED,
    QUIC_OPER_TYPE_TIMER_EXPIRED,
    QUIC_OPER_TYPE_TRACE_RUNDOWN,
    QUIC_OPER_TYPE_ROUTE_COMPLETION,





    QUIC_OPER_TYPE_VERSION_NEGOTIATION,
    QUIC_OPER_TYPE_STATELESS_RESET,
    QUIC_OPER_TYPE_RETRY,

} QUIC_OPERATION_TYPE;

typedef enum QUIC_API_TYPE {

    QUIC_API_TYPE_CONN_CLOSE,
    QUIC_API_TYPE_CONN_SHUTDOWN,
    QUIC_API_TYPE_CONN_START,
    QUIC_API_TYPE_CONN_SET_CONFIGURATION,
    QUIC_API_TYPE_CONN_SEND_RESUMPTION_TICKET,

    QUIC_API_TYPE_STRM_CLOSE,
    QUIC_API_TYPE_STRM_SHUTDOWN,
    QUIC_API_TYPE_STRM_START,
    QUIC_API_TYPE_STRM_SEND,
    QUIC_API_TYPE_STRM_RECV_COMPLETE,
    QUIC_API_TYPE_STRM_RECV_SET_ENABLED,

    QUIC_API_TYPE_SET_PARAM,
    QUIC_API_TYPE_GET_PARAM,

    QUIC_API_TYPE_DATAGRAM_SEND,
    QUIC_API_TYPE_CONN_COMPLETE_RESUMPTION_TICKET_VALIDATION,
    QUIC_API_TYPE_CONN_COMPLETE_CERTIFICATE_VALIDATION,
    QUIC_API_TYPE_STRM_PROVIDE_RECV_BUFFERS,
    QUIC_API_TYPE_CONN_EXPORT_KEYING_MATERIAL,

} QUIC_API_TYPE;

typedef enum QUIC_CONN_START_FLAGS {
    QUIC_CONN_START_FLAG_NONE =              0x00000000U,
    QUIC_CONN_START_FLAG_FAIL_SILENTLY =     0x00000001U
} QUIC_CONN_START_FLAGS;





typedef struct QUIC_API_CONTEXT {

    QUIC_API_TYPE Type;








    QUIC_STATUS* Status;




    CXPLAT_EVENT* Completed;

    union {
        struct {
            void* Reserved;
        } CONN_OPEN;
        struct {
            void* Reserved;
        } CONN_CLOSED;
        struct {
            QUIC_CONNECTION_SHUTDOWN_FLAGS Flags;
            BOOLEAN RegistrationShutdown : 1;
            BOOLEAN TransportShutdown : 1;
            QUIC_VAR_INT ErrorCode;
        } CONN_SHUTDOWN;
        struct {
            QUIC_CONFIGURATION* Configuration;
            _Null_terminated_
            const char* ServerName;
            uint16_t ServerPort;
            QUIC_ADDRESS_FAMILY Family;
            QUIC_CONN_START_FLAGS Flags;
        } CONN_START;
        struct {
            QUIC_CONFIGURATION* Configuration;
        } CONN_SET_CONFIGURATION;
        struct {
            QUIC_SEND_RESUMPTION_FLAGS Flags;
            uint8_t* ResumptionAppData;
            uint16_t AppDataLength;
        } CONN_SEND_RESUMPTION_TICKET;

        struct {
            BOOLEAN Result;
        } CONN_COMPLETE_RESUMPTION_TICKET_VALIDATION;

        struct {
            QUIC_TLS_ALERT_CODES TlsAlert;
            BOOLEAN Result;
        } CONN_COMPLETE_CERTIFICATE_VALIDATION;

        struct {
            QUIC_STREAM_OPEN_FLAGS Flags;
            QUIC_STREAM_CALLBACK_HANDLER Handler;
            void* Context;
            HQUIC* NewStream;
        } STRM_OPEN;
        struct {
            QUIC_STREAM* Stream;
        } STRM_CLOSE;
        struct {
            QUIC_STREAM* Stream;
            QUIC_STREAM_START_FLAGS Flags;
        } STRM_START;
        struct {
            QUIC_STREAM* Stream;
            QUIC_STREAM_SHUTDOWN_FLAGS Flags;
            QUIC_VAR_INT ErrorCode;
        } STRM_SHUTDOWN;
        struct {
            QUIC_STREAM* Stream;
        } STRM_SEND;
        struct {
            QUIC_STREAM* Stream;
        } STRM_RECV_COMPLETE;
        struct {
            QUIC_STREAM* Stream;
            BOOLEAN IsEnabled;
        } STRM_RECV_SET_ENABLED;
        struct {
            QUIC_STREAM* Stream;
            CXPLAT_LIST_ENTRY  Chunks;
        } STRM_PROVIDE_RECV_BUFFERS;

        struct {
            HQUIC Handle;
            uint32_t Param;
            uint32_t BufferLength;
            const void* Buffer;
        } SET_PARAM;
        struct {
            HQUIC Handle;
            uint32_t Param;
            uint32_t* BufferLength;
            void* Buffer;
        } GET_PARAM;
        struct {
            const QUIC_KEYING_MATERIAL_CONFIG* Config;
            _Field_size_bytes_(Config->OutputLength)
                uint8_t* Output;
        } CONN_EXPORT_KEYING_MATERIAL;
    };

} QUIC_API_CONTEXT;

typedef enum QUIC_CONN_TIMER_TYPE {

    QUIC_CONN_TIMER_PACING,
    QUIC_CONN_TIMER_ACK_DELAY,
    QUIC_CONN_TIMER_LOSS_DETECTION,
    QUIC_CONN_TIMER_KEEP_ALIVE,
    QUIC_CONN_TIMER_IDLE,
    QUIC_CONN_TIMER_SHUTDOWN,
    QUIC_CONN_TIMER_PATH_VALIDATION,

    QUIC_CONN_TIMER_COUNT

} QUIC_CONN_TIMER_TYPE;

typedef struct QUIC_STATELESS_CONTEXT {
    QUIC_BINDING* Binding;
    QUIC_WORKER* Worker;
    QUIC_ADDR RemoteAddress;
    CXPLAT_LIST_ENTRY ListEntry;
    CXPLAT_HASHTABLE_ENTRY TableEntry;
    QUIC_RX_PACKET* Packet;
    uint32_t CreationTimeMs;
    uint8_t HasBindingRef : 1;
    uint8_t IsProcessed : 1;
    uint8_t IsExpired : 1;
} QUIC_STATELESS_CONTEXT;




typedef struct QUIC_OPERATION {

    CXPLAT_LIST_ENTRY Link;
    QUIC_OPERATION_TYPE Type;







    BOOLEAN FreeAfterProcess;




    uint32_t QueueTimeUs;

    union {
        struct {
            void* Reserved;
        } INITIALIZE;
        struct {
            QUIC_API_CONTEXT* Context;
        } API_CALL;
        struct {
            void* Reserved;
        } FLUSH_RECEIVE;
        struct {
            QUIC_ADDR RemoteAddress;
        } UNREACHABLE;
        struct {
            QUIC_STREAM* Stream;
        } FLUSH_STREAM_RECEIVE;
        struct {
            void* Reserved;
        } FLUSH_SEND;
        struct {
            QUIC_CONN_TIMER_TYPE Type;
        } TIMER_EXPIRED;
        struct {
            QUIC_STATELESS_CONTEXT* Context;
        } STATELESS;
        struct {
            uint8_t PhysicalAddress[6];
            uint32_t PathId;
            BOOLEAN Succeeded;
        } ROUTE;
    };

} QUIC_OPERATION;

QUIC_INLINE
_IRQL_requires_max_(DISPATCH_LEVEL)
void
QuicOperLog(
    _In_ const void* Connection,
    _In_ QUIC_OPERATION* Oper
    )
{
    UNREFERENCED_PARAMETER(Connection);
    switch (Oper->Type) {
        case QUIC_OPER_TYPE_API_CALL:
            QuicTraceEvent(
                ConnExecApiOper,
                "[conn][%p] Execute: %u",
                Connection,
                Oper->API_CALL.Context->Type);
            break;
        case QUIC_OPER_TYPE_TIMER_EXPIRED:
            QuicTraceEvent(
                ConnExecTimerOper,
                "[conn][%p] Execute: %u",
                Connection,
                Oper->TIMER_EXPIRED.Type);
            break;
        default:
            QuicTraceEvent(
                ConnExecOper,
                "[conn][%p] Execute: %u",
                Connection,
                Oper->Type);
            break;
    }
}




typedef struct QUIC_OPERATION_QUEUE {




    BOOLEAN ActivelyProcessing;




    CXPLAT_DISPATCH_LOCK Lock;
    CXPLAT_LIST_ENTRY List;
    CXPLAT_LIST_ENTRY** PriorityTail;

} QUIC_OPERATION_QUEUE;




_IRQL_requires_max_(DISPATCH_LEVEL)
void
QuicOperationQueueInitialize(
    _Inout_ QUIC_OPERATION_QUEUE* OperQ
    );




_IRQL_requires_max_(DISPATCH_LEVEL)
void
QuicOperationQueueUninitialize(
    _In_ QUIC_OPERATION_QUEUE* OperQ
    );




_IRQL_requires_max_(DISPATCH_LEVEL)
QUIC_OPERATION*
QuicOperationAlloc(
    _In_ QUIC_PARTITION* Partition,
    _In_ QUIC_OPERATION_TYPE Type
    );




_IRQL_requires_max_(PASSIVE_LEVEL)
void
QuicOperationFree(
    _In_ QUIC_OPERATION* Oper
    );




_IRQL_requires_max_(DISPATCH_LEVEL)
QUIC_INLINE
BOOLEAN
QuicOperationHasPriority(
    _In_ QUIC_OPERATION_QUEUE* OperQ
    )
{
    CxPlatDispatchLockAcquire(&OperQ->Lock);
    BOOLEAN HasPriorityWork = (&OperQ->List.Flink != OperQ->PriorityTail);
    CxPlatDispatchLockRelease(&OperQ->Lock);
    return HasPriorityWork;
}





_IRQL_requires_max_(DISPATCH_LEVEL)
BOOLEAN
QuicOperationEnqueue(
    _In_ QUIC_OPERATION_QUEUE* OperQ,
    _In_ QUIC_PARTITION* Partition,
    _In_ QUIC_OPERATION* Oper
    );






_IRQL_requires_max_(DISPATCH_LEVEL)
BOOLEAN
QuicOperationEnqueuePriority(
    _In_ QUIC_OPERATION_QUEUE* OperQ,
    _In_ QUIC_PARTITION* Partition,
    _In_ QUIC_OPERATION* Oper
    );





_IRQL_requires_max_(DISPATCH_LEVEL)
BOOLEAN
QuicOperationEnqueueFront(
    _In_ QUIC_OPERATION_QUEUE* OperQ,
    _In_ QUIC_PARTITION* Partition,
    _In_ QUIC_OPERATION* Oper
    );




_IRQL_requires_max_(DISPATCH_LEVEL)
QUIC_OPERATION*
QuicOperationDequeue(
    _In_ QUIC_OPERATION_QUEUE* OperQ,
    _In_ QUIC_PARTITION* Partition
    );




_IRQL_requires_max_(DISPATCH_LEVEL)
void
QuicOperationQueueClear(
    _In_ QUIC_OPERATION_QUEUE* OperQ,
    _In_ QUIC_PARTITION* Partition
    );

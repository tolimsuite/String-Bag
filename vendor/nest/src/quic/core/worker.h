


typedef struct QUIC_CACHEALIGN QUIC_WORKER {




    CXPLAT_EXECUTION_CONTEXT ExecutionContext;




    QUIC_PARTITION* Partition;





    CXPLAT_EVENT Done;




    BOOLEAN IsExternal;




    BOOLEAN Enabled;




    BOOLEAN IsActive;




    uint32_t AverageQueueDelay;




    QUIC_TIMER_WHEEL TimerWheel;




    CXPLAT_EVENT Ready;




    CXPLAT_THREAD Thread;




    CXPLAT_DISPATCH_LOCK Lock;




    CXPLAT_LIST_ENTRY Connections;
    CXPLAT_LIST_ENTRY** PriorityConnectionsTail;




    CXPLAT_LIST_ENTRY Listeners;




    CXPLAT_LIST_ENTRY Operations;
    uint32_t OperationCount;
    uint64_t DroppedOperationCount;

} QUIC_WORKER;




typedef struct QUIC_WORKER_POOL {




    uint16_t WorkerCount;




    uint16_t LastWorker;




    _Field_size_(WorkerCount)
    QUIC_WORKER Workers[0];

} QUIC_WORKER_POOL;





_IRQL_requires_max_(DISPATCH_LEVEL)
QUIC_INLINE
BOOLEAN
QuicWorkerIsOverloaded(
    _In_ QUIC_WORKER* Worker
    )
{
    return Worker->AverageQueueDelay > MsQuicLib.Settings.MaxWorkerQueueDelayUs;
}




_IRQL_requires_max_(PASSIVE_LEVEL)
QUIC_STATUS
QuicWorkerPoolInitialize(
    _In_ const QUIC_REGISTRATION* Registration,
    _In_ QUIC_EXECUTION_PROFILE ExecProfile,
    _Out_ QUIC_WORKER_POOL** WorkerPool
    );




_IRQL_requires_max_(PASSIVE_LEVEL)
void
QuicWorkerPoolUninitialize(
    _In_ QUIC_WORKER_POOL* WorkerPool
    );




_IRQL_requires_max_(DISPATCH_LEVEL)
BOOLEAN
QuicWorkerPoolIsOverloaded(
    _In_ QUIC_WORKER_POOL* WorkerPool
    );




_IRQL_requires_max_(DISPATCH_LEVEL)
uint16_t
QuicWorkerPoolGetLeastLoadedWorker(
    _In_ QUIC_WORKER_POOL* WorkerPool
    );




_IRQL_requires_max_(DISPATCH_LEVEL)
void
QuicWorkerAssignConnection(
    _In_ QUIC_WORKER* Worker,
    _In_ QUIC_CONNECTION* Connection
    );





_IRQL_requires_max_(DISPATCH_LEVEL)
void
QuicWorkerQueueConnection(
    _In_ QUIC_WORKER* Worker,
    _In_ QUIC_CONNECTION* Connection
    );





_IRQL_requires_max_(DISPATCH_LEVEL)
void
QuicWorkerQueuePriorityConnection(
    _In_ QUIC_WORKER* Worker,
    _In_ QUIC_CONNECTION* Connection
    );

_IRQL_requires_max_(DISPATCH_LEVEL)
void
QuicWorkerAssignListener(
    _In_ QUIC_WORKER* Worker,
    _In_ QUIC_LISTENER* Listener
    );

_IRQL_requires_max_(DISPATCH_LEVEL)
void
QuicWorkerQueueListener(
    _In_ QUIC_WORKER* Worker,
    _In_ QUIC_LISTENER* Listener
    );





_IRQL_requires_max_(DISPATCH_LEVEL)
void
QuicWorkerQueueOperation(
    _In_ QUIC_WORKER* Worker,
    _In_ QUIC_OPERATION* Operation
    );

BOOLEAN
QuicWorkerPoolIsInPartition(
    _In_ QUIC_WORKER_POOL* WorkerPool,
    _In_ uint16_t PartitionIndex
    );

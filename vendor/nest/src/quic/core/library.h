#if defined(__cplusplus)
extern "C" {
#endif




typedef enum QUIC_HANDLE_TYPE {

    QUIC_HANDLE_TYPE_REGISTRATION,
    QUIC_HANDLE_TYPE_CONFIGURATION,
    QUIC_HANDLE_TYPE_LISTENER,
    QUIC_HANDLE_TYPE_CONNECTION_CLIENT,
    QUIC_HANDLE_TYPE_CONNECTION_SERVER,
    QUIC_HANDLE_TYPE_STREAM

} QUIC_HANDLE_TYPE;




typedef struct QUIC_HANDLE {




    QUIC_HANDLE_TYPE Type;




    void* ClientContext;

} QUIC_HANDLE;

#if DEBUG

typedef enum QUIC_DBG_OBJECT_TYPE {
    QUIC_DBG_OBJECT_TYPE_STREAM,
    QUIC_DBG_OBJECT_TYPE_BINDING,
    QUIC_DBG_OBJECT_TYPE_CONNECTION,
    QUIC_DBG_OBJECT_TYPE_LISTENER,
    QUIC_DBG_OBJECT_TYPE_REGISTRATION,
    QUIC_DBG_OBJECT_TYPE_CONFIGURATION,
    QUIC_DBG_OBJECT_TYPE_MAX
} QUIC_DBG_OBJECT_TYPE;

typedef struct QUIC_DBG_OBJECT_TRACKER {
    CXPLAT_LIST_ENTRY List;
    uint32_t Count;
} QUIC_DBG_OBJECT_TRACKER;

#endif




typedef struct QUIC_LIBRARY {




    BOOLEAN Loaded : 1;




    BOOLEAN LazyInitComplete : 1;




    BOOLEAN CustomExecutions : 1;




    BOOLEAN CustomPartitions : 1;






    BOOLEAN EnableDscpOnRecv : 1;

#ifdef CxPlatVerifierEnabled



    BOOLEAN IsVerifying : 1;
#endif






    BOOLEAN InUse;




    BOOLEAN SendRetryEnabled;




    uint32_t Version[4];




    const char* GitHash;




    QUIC_SETTINGS_INTERNAL Settings;




    CXPLAT_LOCK Lock;




    CXPLAT_DISPATCH_LOCK DatapathLock;




    volatile short LoadRefCount;




    uint16_t OpenRefCount;




    _Field_range_(>, 0)
    uint16_t PartitionCount;




    uint16_t PartitionMask;

#if DEBUG



    long ConnectionCount;
#endif




    uint8_t TimerResolutionMs;




    _Field_range_(0, QUIC_MAX_CID_SID_LENGTH)
    uint8_t CidServerIdLength;

    _Field_range_(QUIC_MIN_INITIAL_CONNECTION_ID_LENGTH, QUIC_CID_MAX_LENGTH)
    uint8_t CidTotalLength;




    uint64_t ConnectionCorrelationId;





    uint64_t HandshakeMemoryLimit;




    uint64_t CurrentHandshakeMemoryUsage;




    CXPLAT_STORAGE* Storage;




    QUIC_GLOBAL_EXECUTION_CONFIG* ExecutionConfig;






    const CXPLAT_XDP_MAP_CONFIG* XdpMapConfigs;
    uint32_t XdpMapConfigCount;




    CXPLAT_DATAPATH* Datapath;




    CXPLAT_LIST_ENTRY Registrations;




    CXPLAT_LIST_ENTRY Bindings;




    QUIC_REGISTRATION* StatelessRegistration;



    CXPLAT_LOCK RegistrationCloseCleanupLock;




    CXPLAT_EVENT RegistrationCloseCleanupEvent;




    BOOLEAN RegistrationCloseCleanupShutdown;




    CXPLAT_THREAD RegistrationCloseCleanupWorker;




    CXPLAT_LIST_ENTRY RegistrationCloseCleanupList;




    CXPLAT_RUNDOWN_REF RegistrationCloseCleanupRundown;




    _Field_size_(PartitionCount)
    QUIC_PARTITION* Partitions;

    struct {



        CXPLAT_DISPATCH_RW_LOCK Lock;




        uint8_t BaseSecret[CXPLAT_AEAD_MAX_SIZE];




        uint32_t SecretLength;




        CXPLAT_AEAD_TYPE AeadAlgorithm;




        uint32_t KeyRotationMs;

    } StatelessRetry;




    CXPLAT_TOEPLITZ_HASH ToeplitzHash;

#if QUIC_TEST_DATAPATH_HOOKS_ENABLED



    QUIC_TEST_DATAPATH_HOOKS* TestDatapathHooks;
#endif





    const uint32_t* DefaultCompatibilityList;
    uint32_t DefaultCompatibilityListLength;




    uint64_t PerfCounterSamplesTime;
    int64_t PerfCounterSamples[QUIC_PERF_COUNTER_MAX];




    CXPLAT_WORKER_POOL* WorkerPool;

#if DEBUG



    CXPLAT_DISPATCH_LOCK DbgLock;





    QUIC_DBG_OBJECT_TRACKER DbgObjectTrackers[QUIC_DBG_OBJECT_TYPE_MAX];
#endif

} QUIC_LIBRARY;

extern QUIC_LIBRARY MsQuicLib;

#if DEBUG
#define QUIC_LIB_VERIFY(Expr) CXPLAT_FRE_ASSERT(Expr)
#elif defined(CxPlatVerifierEnabled)
#define QUIC_LIB_VERIFY(Expr) \
    if (MsQuicLib.IsVerifying) { CXPLAT_FRE_ASSERT(Expr); }
#else
#define QUIC_LIB_VERIFY(Expr)
#endif

QUIC_INLINE
QUIC_PARTITION*
QuicLibraryGetPartitionFromProcessorIndex(
    uint32_t ProcessorIndex
    )
{
    CXPLAT_DBG_ASSERT(MsQuicLib.Partitions != NULL);

    if (MsQuicLib.CustomPartitions) {





        for (uint32_t i = 0; i < MsQuicLib.PartitionCount; ++i) {
            if (ProcessorIndex <= MsQuicLib.Partitions[i].Processor) {
                return &MsQuicLib.Partitions[i];
            }
        }




        return &MsQuicLib.Partitions[MsQuicLib.PartitionCount - 1];
    }





    return &MsQuicLib.Partitions[ProcessorIndex % MsQuicLib.PartitionCount];
}

_IRQL_requires_max_(DISPATCH_LEVEL)
QUIC_INLINE
QUIC_PARTITION*
QuicLibraryGetCurrentPartition(
    void
    )
{
    const uint16_t CurrentProc = (uint16_t)CxPlatProcCurrentNumber();
    return QuicLibraryGetPartitionFromProcessorIndex(CurrentProc);
}

_IRQL_requires_max_(DISPATCH_LEVEL)
QUIC_INLINE
uint16_t
QuicPartitionIdCreate(
    uint16_t BaseIndex
    )
{
    CXPLAT_DBG_ASSERT(BaseIndex < MsQuicLib.PartitionCount);








    uint16_t PartitionId;
    CxPlatRandom(sizeof(PartitionId), &PartitionId);
    return (PartitionId & ~MsQuicLib.PartitionMask) | BaseIndex;
}

_IRQL_requires_max_(DISPATCH_LEVEL)
QUIC_INLINE
uint16_t
QuicPartitionIdGetIndex(
    uint16_t PartitionId
    )
{
    return (PartitionId & MsQuicLib.PartitionMask) % MsQuicLib.PartitionCount;
}

#define QUIC_PERF_SAMPLE_INTERVAL_S    1

_IRQL_requires_max_(DISPATCH_LEVEL)
void
QuicPerfCounterSnapShot(
    _In_ uint64_t TimeDiffUs
    );

_IRQL_requires_max_(DISPATCH_LEVEL)
QUIC_INLINE
void
QuicPerfCounterTrySnapShot(
    _In_ uint64_t TimeNow
    )
{
    uint64_t TimeLast = MsQuicLib.PerfCounterSamplesTime;
    uint64_t TimeDiff = CxPlatTimeDiff64(TimeLast, TimeNow);
    if (TimeDiff < S_TO_US(QUIC_PERF_SAMPLE_INTERVAL_S)) {
        return;
    }

    if ((int64_t)TimeLast !=
        InterlockedCompareExchange64(
            (int64_t*)&MsQuicLib.PerfCounterSamplesTime,
            (int64_t)TimeNow,
            (int64_t)TimeLast)) {
        return;
    }

    QuicPerfCounterSnapShot(TimeDiff);
}





QUIC_INLINE
_Success_(return != NULL)
QUIC_CID_HASH_ENTRY*
QuicCidNewRandomSource(
    _In_opt_ QUIC_CONNECTION* Connection,
    _In_reads_opt_(MsQuicLib.CidServerIdLength)
        const void* ServerID,
    _In_ uint16_t PartitionID,
    _In_ uint8_t PrefixLength,
    _In_reads_(PrefixLength)
        const void* Prefix
    )
{
    CXPLAT_DBG_ASSERT(MsQuicLib.CidTotalLength <= QUIC_MAX_CONNECTION_ID_LENGTH_V1);
    CXPLAT_DBG_ASSERT(MsQuicLib.CidTotalLength == MsQuicLib.CidServerIdLength + QUIC_CID_PID_LENGTH + QUIC_CID_PAYLOAD_LENGTH);
    CXPLAT_DBG_ASSERT(QUIC_CID_PAYLOAD_LENGTH > PrefixLength);

    QUIC_CID_HASH_ENTRY* Entry =
        (QUIC_CID_HASH_ENTRY*)
        CXPLAT_ALLOC_NONPAGED(
            sizeof(QUIC_CID_HASH_ENTRY) +
            MsQuicLib.CidTotalLength,
            QUIC_POOL_CIDHASH);

    if (Entry != NULL) {
        Entry->Connection = Connection;
        CxPlatZeroMemory(&Entry->CID, sizeof(Entry->CID));
        Entry->CID.Length = MsQuicLib.CidTotalLength;

        uint8_t* Data = Entry->CID.Data;
        if (ServerID != NULL) {
            CxPlatCopyMemory(Data, ServerID, MsQuicLib.CidServerIdLength);
        } else {
            CxPlatRandom(MsQuicLib.CidServerIdLength, Data);
        }
        Data += MsQuicLib.CidServerIdLength;

        CXPLAT_STATIC_ASSERT(QUIC_CID_PID_LENGTH == sizeof(PartitionID), "Assumes a 2 byte PID");
        CxPlatCopyMemory(Data, &PartitionID, sizeof(PartitionID));
        Data += sizeof(PartitionID);

        if (PrefixLength) {
            CxPlatCopyMemory(Data, Prefix, PrefixLength);
            Data += PrefixLength;
        }

        CxPlatRandom(QUIC_CID_PAYLOAD_LENGTH - PrefixLength, Data);
    }

    return Entry;
}




_IRQL_requires_max_(PASSIVE_LEVEL)
QUIC_STATUS
QuicLibraryLazyInitialize(
    BOOLEAN AcquireLock
    );

_IRQL_requires_max_(PASSIVE_LEVEL)
void
MsQuicLibraryLazyUninitialize(
    void
    );

_IRQL_requires_max_(PASSIVE_LEVEL)
QUIC_STATUS
QuicLibrarySetGlobalParam(
    _In_ uint32_t Param,
    _In_ uint32_t BufferLength,
    _In_reads_bytes_(BufferLength)
        const void* Buffer
    );

_IRQL_requires_max_(PASSIVE_LEVEL)
_Success_(return == QUIC_STATUS_SUCCESS)
QUIC_STATUS
QuicLibraryGetGlobalParam(
    _In_ uint32_t Param,
    _Inout_ uint32_t* BufferLength,
    _Out_writes_bytes_opt_(*BufferLength)
        void* Buffer
    );

_IRQL_requires_max_(PASSIVE_LEVEL)
QUIC_STATUS
QuicLibrarySetParam(
    _In_ HQUIC Handle,
    _In_ uint32_t Param,
    _In_ uint32_t BufferLength,
    _In_reads_bytes_(BufferLength)
        const void* Buffer
    );

_IRQL_requires_max_(PASSIVE_LEVEL)
QUIC_STATUS
QuicLibraryGetParam(
    _In_ HQUIC Handle,
    _In_ uint32_t Param,
    _Inout_ uint32_t* BufferLength,
    _Out_writes_bytes_opt_(*BufferLength)
        void* Buffer
    );




_IRQL_requires_max_(PASSIVE_LEVEL)
QUIC_STATUS
QuicLibraryGetBinding(
    _In_ const CXPLAT_UDP_CONFIG* UdpConfig,
    _Outptr_ QUIC_BINDING** NewBinding
    );





_IRQL_requires_max_(DISPATCH_LEVEL)
BOOLEAN
QuicLibraryTryAddRefBinding(
    _In_ QUIC_BINDING* Binding
    );






_IRQL_requires_max_(PASSIVE_LEVEL)
void
QuicLibraryReleaseBinding(
    _In_ QUIC_BINDING* Binding
    );





_IRQL_requires_max_(PASSIVE_LEVEL)
BOOLEAN
QuicLibraryOnListenerRegistered(
    _In_ QUIC_LISTENER* Listener
    );




_IRQL_requires_max_(DISPATCH_LEVEL)
QUIC_WORKER*
QuicLibraryGetWorker(
    _In_ const QUIC_RX_PACKET* Packet
    );




_IRQL_requires_max_(DISPATCH_LEVEL)
void
QuicLibraryOnHandshakeConnectionAdded(
    void
    );




_IRQL_requires_max_(DISPATCH_LEVEL)
void
QuicLibraryOnHandshakeConnectionRemoved(
    void
    );




_IRQL_requires_max_(PASSIVE_LEVEL)
QUIC_STATUS
QuicLibraryGenerateStatelessResetToken(
    _In_ QUIC_PARTITION* Partition,
    _In_reads_(MsQuicLib.CidTotalLength)
        const uint8_t* const CID,
    _Out_writes_all_(QUIC_STATELESS_RESET_TOKEN_LENGTH)
        uint8_t* ResetToken
    );

_IRQL_requires_max_(PASSIVE_LEVEL)
QUIC_STATUS
QuicLibrarySetRetryKeyConfig(
    _In_ const QUIC_STATELESS_RETRY_CONFIG* Config
    );

#if DEBUG

_IRQL_requires_max_(PASSIVE_LEVEL)
void
QuicLibraryInitializeDbg(
    void
    );

_IRQL_requires_max_(PASSIVE_LEVEL)
void
QuicLibraryUninitializeDbg(
    void
    );

_IRQL_requires_max_(DISPATCH_LEVEL)
void
QuicLibraryTrackDbgObject(
    QUIC_DBG_OBJECT_TYPE Type,
    CXPLAT_LIST_ENTRY* ObjectEntry
    );

_IRQL_requires_max_(DISPATCH_LEVEL)
void
QuicLibraryUntrackDbgObject(
    QUIC_DBG_OBJECT_TYPE Type,
    CXPLAT_LIST_ENTRY* ObjectEntry
    );

#endif

#if defined(__cplusplus)
}
#endif

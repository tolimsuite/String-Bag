



#define QUIC_EXECUTION_PROFILE_TYPE_INTERNAL ((QUIC_EXECUTION_PROFILE)0xFF)




typedef enum QUIC_CONNECTION_ACCEPT_RESULT {
    QUIC_CONNECTION_ACCEPT,
    QUIC_CONNECTION_REJECT_NO_LISTENER,
    QUIC_CONNECTION_REJECT_BUSY,
    QUIC_CONNECTION_REJECT_APP
} QUIC_CONNECTION_ACCEPT_RESULT;

typedef enum QUIC_REGISTRATION_REF {

    QUIC_REG_REF_HANDLE_OWNER,
    QUIC_REG_REF_CONFIGURATION,
    QUIC_REG_REF_CONNECTION,
    QUIC_REG_REF_LISTENER,

    QUIC_REG_REF_COUNT

} QUIC_REGISTRATION_REF;




typedef struct QUIC_REGISTRATION {

#ifdef __cplusplus
    struct QUIC_HANDLE _;
#else
    struct QUIC_HANDLE;
#endif

#ifdef CxPlatVerifierEnabledByAddr



    BOOLEAN IsVerifying : 1;
#endif





    BOOLEAN NoPartitioning : 1;




    BOOLEAN ShuttingDown : 1;




    QUIC_EXECUTION_PROFILE ExecProfile;




    QUIC_CONNECTION_SHUTDOWN_FLAGS ShutdownFlags;




    CXPLAT_LIST_ENTRY Link;

#if DEBUG



    CXPLAT_LIST_ENTRY DbgObjectLink;
#endif




    QUIC_WORKER_POOL* WorkerPool;




    CXPLAT_LOCK ConfigLock;




    CXPLAT_LIST_ENTRY Configurations;




    CXPLAT_DISPATCH_LOCK ConnectionLock;




    CXPLAT_LIST_ENTRY Connections;




    CXPLAT_LIST_ENTRY Listeners;




    CXPLAT_RUNDOWN_REF Rundown;

#if DEBUG





    CXPLAT_REF_COUNT RefTypeBiasedCount[QUIC_REG_REF_COUNT];
#endif




    uint64_t ShutdownErrorCode;




    CXPLAT_EVENT CloseEvent;




    CXPLAT_THREAD CloseThread;




    CXPLAT_LIST_ENTRY CloseCleanupEntry;




    QUIC_REGISTRATION_CLOSE_CALLBACK_HANDLER CloseCompleteHandler;




    void* CloseCompleteContext;




    uint8_t AppNameLength;
    char AppName[0];

} QUIC_REGISTRATION;

#ifdef CxPlatVerifierEnabledByAddr
#define QUIC_REG_VERIFY(Registration, Expr) \
    if (Registration->IsVerifying) { CXPLAT_FRE_ASSERT(Expr); }
#elif defined(CxPlatVerifierEnabled)
#define QUIC_REG_VERIFY(Registration, Expr) \
    if (MsQuicLib.IsVerifying) { CXPLAT_FRE_ASSERT(Expr); }
#else
#define QUIC_REG_VERIFY(Registration, Expr)
#endif




_IRQL_requires_max_(DISPATCH_LEVEL)
QUIC_INLINE
BOOLEAN
QuicRegistrationRundownAcquire(
    _In_ QUIC_REGISTRATION* Registration,
    _In_ QUIC_REGISTRATION_REF Ref
    )
{
    BOOLEAN Result = CxPlatRundownAcquire(&Registration->Rundown);
#if DEBUG
    if (Result) {



        CxPlatRefIncrement(&Registration->RefTypeBiasedCount[Ref]);
    }
#else
    UNREFERENCED_PARAMETER(Ref);
#endif

    return Result;
}




_IRQL_requires_max_(DISPATCH_LEVEL)
QUIC_INLINE
void
QuicRegistrationRundownRelease(
    _In_ QUIC_REGISTRATION* Registration,
    _In_ QUIC_REGISTRATION_REF Ref
    )
{
#if DEBUG
    CXPLAT_DBG_ASSERT(!CxPlatRefDecrement(&Registration->RefTypeBiasedCount[Ref]));
#else
    UNREFERENCED_PARAMETER(Ref);
#endif

    CxPlatRundownRelease(&Registration->Rundown);
}




_IRQL_requires_max_(PASSIVE_LEVEL)
void
QuicRegistrationTraceRundown(
    _In_ QUIC_REGISTRATION* Registration
    );




_IRQL_requires_max_(PASSIVE_LEVEL)
void
QuicRegistrationSettingsChanged(
    _Inout_ QUIC_REGISTRATION* Registration
    );





_IRQL_requires_max_(DISPATCH_LEVEL)
BOOLEAN
QuicRegistrationAcceptConnection(
    _In_ QUIC_REGISTRATION* Registration,
    _In_ QUIC_CONNECTION* Connection
    );





_IRQL_requires_max_(DISPATCH_LEVEL)
void
QuicRegistrationQueueNewConnection(
    _In_ QUIC_REGISTRATION* Registration,
    _In_ QUIC_CONNECTION* Connection
    );




_IRQL_requires_max_(PASSIVE_LEVEL)
QUIC_STATUS
QuicRegistrationParamSet(
    _In_ QUIC_REGISTRATION* Registration,
    _In_ uint32_t Param,
    _In_ uint32_t BufferLength,
    _In_reads_bytes_(BufferLength)
        const void* Buffer
    );




_IRQL_requires_max_(PASSIVE_LEVEL)
QUIC_STATUS
QuicRegistrationParamGet(
    _In_ QUIC_REGISTRATION* Registration,
    _In_ uint32_t Param,
    _Inout_ uint32_t* BufferLength,
    _Out_writes_bytes_opt_(*BufferLength)
        void* Buffer
    );

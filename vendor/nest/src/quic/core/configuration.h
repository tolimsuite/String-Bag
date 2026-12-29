


typedef enum QUIC_CONFIGURATION_REF {

    QUIC_CONF_REF_HANDLE,
    QUIC_CONF_REF_CONNECTION,
    QUIC_CONF_REF_LOAD_CRED,
    QUIC_CONF_REF_CONN_START_OP,
    QUIC_CONF_REF_CONN_SET_OP,

    QUIC_CONF_REF_COUNT
} QUIC_CONFIGURATION_REF;




typedef struct QUIC_CONFIGURATION {

#ifdef __cplusplus
    struct QUIC_HANDLE _;
#else
    struct QUIC_HANDLE;
#endif




    QUIC_REGISTRATION* Registration;




    CXPLAT_LIST_ENTRY Link;

#if DEBUG



    CXPLAT_LIST_ENTRY DbgObjectLink;
#endif




    CXPLAT_REF_COUNT RefCount;

#if DEBUG





    CXPLAT_REF_COUNT RefTypeBiasedCount[QUIC_CONF_REF_COUNT];
#endif




    CXPLAT_SEC_CONFIG* SecurityConfig;

#ifdef QUIC_COMPARTMENT_ID



    QUIC_COMPARTMENT_ID CompartmentId;
#endif

#ifdef QUIC_SILO



    QUIC_SILO Silo;




    CXPLAT_STORAGE* Storage;
#endif

#ifdef QUIC_OWNING_PROCESS



    QUIC_PROCESS OwningProcess;
#endif
    CXPLAT_STORAGE* AppSpecificStorage;




    QUIC_SETTINGS_INTERNAL Settings;

    uint16_t AlpnListLength;
    uint8_t AlpnList[0];

} QUIC_CONFIGURATION;

#ifdef QUIC_SILO

#define QuicConfigurationAttachSilo(Configuration) \
    QUIC_SILO PrevSilo = (Configuration == NULL || Configuration->Silo == NULL) ? \
        QUIC_SILO_INVALID : QuicSiloAttach(Configuration->Silo)

#define QuicConfigurationDetachSilo() \
    if (PrevSilo != QUIC_SILO_INVALID) {\
        QuicSiloDetatch(PrevSilo); \
    }

#else

#define QuicConfigurationAttachSilo(Configuration)
#define QuicConfigurationDetachSilo()

#endif




_IRQL_requires_max_(PASSIVE_LEVEL)
void
QuicConfigurationUninitialize(
    _In_ __drv_freesMem(Mem) QUIC_CONFIGURATION* Configuration
    );




QUIC_INLINE
void
QuicConfigurationAddRef(
    _In_ QUIC_CONFIGURATION* Configuration,
    _In_ QUIC_CONFIGURATION_REF Ref
    )
{
    CxPlatRefIncrement(&Configuration->RefCount);
#if DEBUG
    CxPlatRefIncrement(&Configuration->RefTypeBiasedCount[Ref]);
#else
    UNREFERENCED_PARAMETER(Ref);
#endif
}




QUIC_INLINE
void
QuicConfigurationRelease(
    _In_ QUIC_CONFIGURATION* Configuration,
    _In_ QUIC_CONFIGURATION_REF Ref
    )
{
#if DEBUG
    CXPLAT_DBG_ASSERT(!CxPlatRefDecrement(&Configuration->RefTypeBiasedCount[Ref]));
#else
    UNREFERENCED_PARAMETER(Ref);
#endif
    if (CxPlatRefDecrement(&Configuration->RefCount)) {
        QuicConfigurationUninitialize(Configuration);
    }
}




_IRQL_requires_max_(PASSIVE_LEVEL)
void
QuicConfigurationTraceRundown(
    _In_ QUIC_CONFIGURATION* Configuration
    );




_IRQL_requires_max_(PASSIVE_LEVEL)
_Function_class_(CXPLAT_STORAGE_CHANGE_CALLBACK)
void
QuicConfigurationSettingsChanged(
    _Inout_ QUIC_CONFIGURATION* Configuration
    );




_IRQL_requires_max_(PASSIVE_LEVEL)
QUIC_STATUS
QuicConfigurationParamGet(
    _In_ QUIC_CONFIGURATION* Configuration,
    _In_ uint32_t Param,
    _Inout_ uint32_t* BufferLength,
    _Out_writes_bytes_opt_(*BufferLength)
        void* Buffer
    );




_IRQL_requires_max_(PASSIVE_LEVEL)
QUIC_STATUS
QuicConfigurationParamSet(
    _In_ QUIC_CONFIGURATION* Configuration,
    _In_ uint32_t Param,
    _In_ uint32_t BufferLength,
    _In_reads_bytes_(BufferLength)
        const void* Buffer
    );

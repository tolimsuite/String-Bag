#pragma once

#include "msquic.h"
#include "quic_crypt.h"

#if defined(__cplusplus)
extern "C" {
#endif

#pragma warning(disable:4201)
#pragma warning(disable:4214)

typedef struct CXPLAT_SEC_CONFIG CXPLAT_SEC_CONFIG;
typedef struct QUIC_CONNECTION QUIC_CONNECTION;
typedef struct CXPLAT_TLS CXPLAT_TLS;
typedef struct QUIC_TLS_SECRETS QUIC_TLS_SECRETS;

#define TLS_EXTENSION_TYPE_APPLICATION_LAYER_PROTOCOL_NEGOTIATION   0x0010
#define TLS_EXTENSION_TYPE_QUIC_TRANSPORT_PARAMETERS_DRAFT          0xffa5
#define TLS_EXTENSION_TYPE_QUIC_TRANSPORT_PARAMETERS                0x0039




#define TLS_SMALL_ALPN_BUFFER_SIZE  16




extern uint16_t CxPlatTlsTPHeaderSize;

typedef enum CXPLAT_TLS_ALERT_CODES {

    CXPLAT_TLS_ALERT_CODE_HANDSHAKE_FAILURE = 40,
    CXPLAT_TLS_ALERT_CODE_BAD_CERTIFICATE = 42,
    CXPLAT_TLS_ALERT_CODE_CERTIFICATE_EXPIRED = 45,
    CXPLAT_TLS_ALERT_CODE_UNKNOWN_CA = 48,
    CXPLAT_TLS_ALERT_CODE_INTERNAL_ERROR = 80,
    CXPLAT_TLS_ALERT_CODE_USER_CANCELED = 90,
    CXPLAT_TLS_ALERT_CODE_REQUIRED_CERTIFICATE = 116,
    CXPLAT_TLS_ALERT_CODE_NO_APPLICATION_PROTOCOL = 120,

} CXPLAT_TLS_ALERT_CODES;

typedef enum CXPLAT_TLS_CREDENTIAL_FLAGS {

    CXPLAT_TLS_CREDENTIAL_FLAG_NONE                 = 0x0000,
    CXPLAT_TLS_CREDENTIAL_FLAG_DISABLE_RESUMPTION   = 0x0001,

} CXPLAT_TLS_CREDENTIAL_FLAGS;




typedef
_IRQL_requires_max_(DISPATCH_LEVEL)
void
(CXPLAT_TLS_PROCESS_COMPLETE_CALLBACK)(
    _In_ QUIC_CONNECTION* Connection
    );

typedef CXPLAT_TLS_PROCESS_COMPLETE_CALLBACK *CXPLAT_TLS_PROCESS_COMPLETE_CALLBACK_HANDLER;





typedef
_IRQL_requires_max_(PASSIVE_LEVEL)
BOOLEAN
(CXPLAT_TLS_RECEIVE_TP_CALLBACK)(
    _In_ QUIC_CONNECTION* Connection,
    _In_ uint16_t TPLength,
    _In_reads_(TPLength) const uint8_t* TPBuffer
    );

typedef CXPLAT_TLS_RECEIVE_TP_CALLBACK *CXPLAT_TLS_RECEIVE_TP_CALLBACK_HANDLER;





typedef
_IRQL_requires_max_(PASSIVE_LEVEL)
BOOLEAN
(CXPLAT_TLS_RECEIVE_TICKET_CALLBACK)(
    _In_ QUIC_CONNECTION* Connection,
    _In_ uint32_t TicketLength,
    _In_reads_(TicketLength) const uint8_t* Ticket
    );

typedef CXPLAT_TLS_RECEIVE_TICKET_CALLBACK *CXPLAT_TLS_RECEIVE_TICKET_CALLBACK_HANDLER;




typedef
_IRQL_requires_max_(PASSIVE_LEVEL)
BOOLEAN
(CXPLAT_TLS_PEER_CERTIFICATE_RECEIVED_CALLBACK)(
    _In_ QUIC_CONNECTION* Connection,
    _In_opt_ QUIC_CERTIFICATE* Certificate,
    _In_opt_ QUIC_CERTIFICATE_CHAIN* Chain,
    _In_ uint32_t DeferredErrorFlags,
    _In_ QUIC_STATUS DeferredStatus
    );

typedef CXPLAT_TLS_PEER_CERTIFICATE_RECEIVED_CALLBACK *CXPLAT_TLS_PEER_CERTIFICATE_RECEIVED_CALLBACK_HANDLER;

typedef struct CXPLAT_TLS_CALLBACKS {




    CXPLAT_TLS_RECEIVE_TP_CALLBACK_HANDLER ReceiveTP;




    CXPLAT_TLS_RECEIVE_TICKET_CALLBACK_HANDLER ReceiveTicket;





    CXPLAT_TLS_PEER_CERTIFICATE_RECEIVED_CALLBACK_HANDLER CertificateReceived;

} CXPLAT_TLS_CALLBACKS;




typedef struct CXPLAT_TLS_CONFIG {

    BOOLEAN IsServer;




    QUIC_CONNECTION* Connection;




    const QUIC_HKDF_LABELS* HkdfLabels;




    CXPLAT_SEC_CONFIG* SecConfig;






    const uint8_t* AlpnBuffer;
    uint16_t AlpnBufferLength;




    uint16_t TPType;




    const char* ServerName;





    const uint8_t* ResumptionTicketBuffer;
    uint32_t ResumptionTicketLength;





    const uint8_t* LocalTPBuffer;
    uint32_t LocalTPLength;





    QUIC_TLS_SECRETS* TlsSecrets;

} CXPLAT_TLS_CONFIG;




typedef enum CXPLAT_TLS_RESULT_FLAGS {

    CXPLAT_TLS_RESULT_CONTINUE            = 0x0001,
    CXPLAT_TLS_RESULT_DATA                = 0x0002,
    CXPLAT_TLS_RESULT_READ_KEY_UPDATED    = 0x0004,
    CXPLAT_TLS_RESULT_WRITE_KEY_UPDATED   = 0x0008,
    CXPLAT_TLS_RESULT_EARLY_DATA_ACCEPT   = 0x0010,
    CXPLAT_TLS_RESULT_EARLY_DATA_REJECT   = 0x0020,
    CXPLAT_TLS_RESULT_HANDSHAKE_COMPLETE  = 0x0040,
    CXPLAT_TLS_RESULT_ERROR               = 0x8000

} CXPLAT_TLS_RESULT_FLAGS;

typedef enum CXPLAT_TLS_DATA_TYPE {

    CXPLAT_TLS_CRYPTO_DATA,
    CXPLAT_TLS_TICKET_DATA

} CXPLAT_TLS_DATA_TYPE;




typedef enum CXPLAT_TLS_EARLY_DATA_STATE {

    CXPLAT_TLS_EARLY_DATA_UNKNOWN,
    CXPLAT_TLS_EARLY_DATA_UNSUPPORTED,
    CXPLAT_TLS_EARLY_DATA_REJECTED,
    CXPLAT_TLS_EARLY_DATA_ACCEPTED

} CXPLAT_TLS_EARLY_DATA_STATE;




typedef struct CXPLAT_TLS_PROCESS_STATE {




    BOOLEAN HandshakeComplete : 1;




    BOOLEAN SessionResumed : 1;




    CXPLAT_TLS_EARLY_DATA_STATE EarlyDataState;




    QUIC_PACKET_KEY_TYPE ReadKey;




    QUIC_PACKET_KEY_TYPE WriteKey;




    uint16_t AlertCode;




    uint16_t BufferLength;




    uint16_t BufferAllocLength;




    uint32_t BufferTotalLength;





    uint32_t BufferOffsetHandshake;





    uint32_t BufferOffset1Rtt;





    uint8_t* Buffer;






    uint8_t SmallAlpnBuffer[TLS_SMALL_ALPN_BUFFER_SIZE];





    const uint8_t* NegotiatedAlpn;




    QUIC_PACKET_KEY* ReadKeys[QUIC_PACKET_KEY_COUNT];




    QUIC_PACKET_KEY* WriteKeys[QUIC_PACKET_KEY_COUNT];




    const uint8_t* ClientAlpnList;
    uint16_t ClientAlpnListLength;

} CXPLAT_TLS_PROCESS_STATE;

typedef
_IRQL_requires_max_(PASSIVE_LEVEL)
_Function_class_(CXPLAT_SEC_CONFIG_CREATE_COMPLETE)
void
(QUIC_API CXPLAT_SEC_CONFIG_CREATE_COMPLETE)(
    _In_ const QUIC_CREDENTIAL_CONFIG* CredConfig,
    _In_opt_ void* Context,
    _In_ QUIC_STATUS Status,
    _In_opt_ CXPLAT_SEC_CONFIG* SecurityConfig
    );

typedef CXPLAT_SEC_CONFIG_CREATE_COMPLETE *CXPLAT_SEC_CONFIG_CREATE_COMPLETE_HANDLER;




_IRQL_requires_max_(DISPATCH_LEVEL)
QUIC_TLS_PROVIDER
CxPlatTlsGetProvider(
    void
    );




_IRQL_requires_max_(PASSIVE_LEVEL)
QUIC_STATUS
CxPlatTlsSecConfigCreate(
    _In_ const QUIC_CREDENTIAL_CONFIG* CredConfig,
    _In_ CXPLAT_TLS_CREDENTIAL_FLAGS TlsCredFlags,
    _In_ const CXPLAT_TLS_CALLBACKS* TlsCallbacks,
    _In_opt_ void* Context,
    _In_ CXPLAT_SEC_CONFIG_CREATE_COMPLETE_HANDLER CompletionHandler
    );




_IRQL_requires_max_(PASSIVE_LEVEL)
void
CxPlatTlsSecConfigDelete(
    __drv_freesMem(ServerConfig) _Frees_ptr_ _In_
        CXPLAT_SEC_CONFIG* SecurityConfig
    );




_IRQL_requires_max_(PASSIVE_LEVEL)
QUIC_STATUS
CxPlatTlsSecConfigSetTicketKeys(
    _In_ CXPLAT_SEC_CONFIG* SecurityConfig,
    _In_reads_(KeyCount) QUIC_TICKET_KEY_CONFIG* KeyConfig,
    _In_ uint8_t KeyCount
    );




_IRQL_requires_max_(PASSIVE_LEVEL)
QUIC_STATUS
CxPlatTlsInitialize(
    _In_ const CXPLAT_TLS_CONFIG* Config,
    _Inout_ CXPLAT_TLS_PROCESS_STATE* State,
    _Out_ CXPLAT_TLS** NewTlsContext
    );




_IRQL_requires_max_(PASSIVE_LEVEL)
void
CxPlatTlsUninitialize(
    _In_opt_ CXPLAT_TLS* TlsContext
    );




_IRQL_requires_max_(PASSIVE_LEVEL)
void
CxPlatTlsUpdateHkdfLabels(
    _In_ CXPLAT_TLS* TlsContext,
    _In_ const QUIC_HKDF_LABELS* const Labels
    );







_IRQL_requires_max_(PASSIVE_LEVEL)
CXPLAT_TLS_RESULT_FLAGS
CxPlatTlsProcessData(
    _In_ CXPLAT_TLS* TlsContext,
    _In_ CXPLAT_TLS_DATA_TYPE DataType,
    _In_reads_bytes_(*BufferLength)
        const uint8_t * Buffer,
    _Inout_ uint32_t * BufferLength,
    _Inout_ CXPLAT_TLS_PROCESS_STATE* State
    );




_IRQL_requires_max_(PASSIVE_LEVEL)
QUIC_STATUS
CxPlatSecConfigParamSet(
    _In_ CXPLAT_SEC_CONFIG* TlsContext,
    _In_ uint32_t Param,
    _In_ uint32_t BufferLength,
    _In_reads_bytes_(BufferLength)
        const void* Buffer
    );




_IRQL_requires_max_(PASSIVE_LEVEL)
QUIC_STATUS
CxPlatSecConfigParamGet(
    _In_ CXPLAT_SEC_CONFIG* TlsContext,
    _In_ uint32_t Param,
    _Inout_ uint32_t* BufferLength,
    _Inout_updates_bytes_opt_(*BufferLength)
        void* Buffer
    );




_IRQL_requires_max_(PASSIVE_LEVEL)
QUIC_STATUS
CxPlatTlsParamSet(
    _In_ CXPLAT_TLS* TlsContext,
    _In_ uint32_t Param,
    _In_ uint32_t BufferLength,
    _In_reads_bytes_(BufferLength)
        const void* Buffer
    );




_IRQL_requires_max_(PASSIVE_LEVEL)
QUIC_STATUS
CxPlatTlsParamGet(
    _In_ CXPLAT_TLS* TlsContext,
    _In_ uint32_t Param,
    _Inout_ uint32_t* BufferLength,
    _Inout_updates_bytes_opt_(*BufferLength)
        void* Buffer
    );





_IRQL_requires_max_(PASSIVE_LEVEL)
QUIC_STATUS
CxPlatTlsExportKeyingMaterial(
    _In_ CXPLAT_TLS* TlsContext,
    _In_z_ const char* Label,
    _In_reads_bytes_opt_(ContextLength) const uint8_t* Context,
    _In_ uint32_t ContextLength,
    _Out_writes_bytes_(OutputLength) uint8_t* Output,
    _In_ uint32_t OutputLength
    );






QUIC_INLINE
const uint8_t*
CxPlatTlsAlpnFindInList(
    _In_ uint16_t AlpnListLength,
    _In_reads_(AlpnListLength)
        const uint8_t* AlpnList,
    _In_ uint8_t FindAlpnLength,
    _In_reads_(FindAlpnLength)
        const uint8_t* FindAlpn
    )
{
    while (AlpnListLength != 0) {
        CXPLAT_DBG_ASSERT(AlpnList[0] + 1 <= AlpnListLength);
        if (AlpnList[0] == FindAlpnLength &&
            memcmp(AlpnList+1, FindAlpn, FindAlpnLength) == 0) {
            return AlpnList;
        }
        AlpnListLength -= AlpnList[0] + 1;
        AlpnList += (size_t)AlpnList[0] + (size_t)1;
    }
    return NULL;
}




_Success_(return==TRUE)
BOOLEAN
QuicTlsPopulateOffloadKeys(
    _Inout_ CXPLAT_TLS* TlsContext,
    _In_ const QUIC_PACKET_KEY* const PacketKey,
    _In_z_ const char* const SecretName,
    _Inout_ CXPLAT_QEO_CONNECTION* Offload
    );

#if defined(__cplusplus)
}
#endif

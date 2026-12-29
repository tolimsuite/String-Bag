#pragma once

#include "quic_datapath.h"

#if defined(__cplusplus)
extern "C" {
#endif

typedef struct CXPLAT_PCP CXPLAT_PCP;

#define CXPLAT_PCP_NONCE_LENGTH 12





typedef enum CXPLAT_PCP_EVENT_TYPE {
    CXPLAT_PCP_EVENT_FAILURE = 0,
    CXPLAT_PCP_EVENT_MAP     = 1,
    CXPLAT_PCP_EVENT_PEER    = 2
} CXPLAT_PCP_EVENT_TYPE;

typedef struct CXPLAT_PCP_EVENT {
    CXPLAT_PCP_EVENT_TYPE Type;
    union {
        struct {
            uint8_t Nonce[CXPLAT_PCP_NONCE_LENGTH];
            const QUIC_ADDR* InternalAddress;
            uint8_t ErrorCode;
        } FAILURE;

        struct {
            uint8_t Nonce[CXPLAT_PCP_NONCE_LENGTH];
            uint32_t LifetimeSeconds;
            const QUIC_ADDR* InternalAddress;
            const QUIC_ADDR* ExternalAddress;
        } MAP;

        struct {
            uint8_t Nonce[CXPLAT_PCP_NONCE_LENGTH];
            uint32_t LifetimeSeconds;
            const QUIC_ADDR* InternalAddress;
            const QUIC_ADDR* ExternalAddress;
            const QUIC_ADDR* RemotePeerAddress;
        } PEER;
    };
} CXPLAT_PCP_EVENT;




typedef
_IRQL_requires_max_(DISPATCH_LEVEL)
_Function_class_(CXPLAT_PCP_CALLBACK)
void
(CXPLAT_PCP_CALLBACK)(
    _In_ CXPLAT_PCP* PcpContext,
    _In_ void* Context,
    _In_ const CXPLAT_PCP_EVENT* Event
    );

typedef CXPLAT_PCP_CALLBACK *CXPLAT_PCP_CALLBACK_HANDLER;




_IRQL_requires_max_(PASSIVE_LEVEL)
QUIC_STATUS
CxPlatPcpInitialize(
    _In_ CXPLAT_DATAPATH* Datapath,
    _In_ void* Context,
    _In_ CXPLAT_PCP_CALLBACK_HANDLER Handler,
    _Out_ CXPLAT_PCP** PcpContext
    );




_IRQL_requires_max_(PASSIVE_LEVEL)
void
CxPlatPcpUninitialize(
    _In_ CXPLAT_PCP* PcpContext
    );




_IRQL_requires_max_(DISPATCH_LEVEL)
QUIC_STATUS
CxPlatPcpSendMapRequest(
    _In_ CXPLAT_PCP* PcpContext,
    _In_reads_(CXPLAT_PCP_NONCE_LENGTH)
        const uint8_t* Nonce,
    _In_opt_ const QUIC_ADDR* LocalAddress,
    _In_ uint16_t InternalPort,
    _In_ uint32_t Lifetime
    );




_IRQL_requires_max_(DISPATCH_LEVEL)
QUIC_STATUS
CxPlatPcpSendPeerRequest(
    _In_ CXPLAT_PCP* PcpContext,
    _In_reads_(CXPLAT_PCP_NONCE_LENGTH)
        const uint8_t* Nonce,
    _In_opt_ const QUIC_ADDR* LocalAddress,
    _In_ const QUIC_ADDR* RemotePeerAddress,
    _In_ uint16_t InternalPort,
    _In_ uint32_t Lifetime
    );

#if defined(__cplusplus)
}
#endif

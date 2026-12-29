#pragma once

#include "quic_platform.h"

#if defined(__cplusplus)
extern "C" {
#endif

#pragma warning(disable:4200)
#pragma warning(disable:4214)




#define CXPLAT_MIN_IPV4_HEADER_SIZE 20




#define CXPLAT_MIN_IPV6_HEADER_SIZE 40




#define CXPLAT_UDP_HEADER_SIZE 8




#define CXPLAT_TCP_HEADER_SIZE 20




#define QUIC_ADDR_EPHEMERAL_PORT_MIN 49152
#define QUIC_ADDR_EPHEMERAL_PORT_MAX 65535




typedef enum CXPLAT_ECN_TYPE {

    CXPLAT_ECN_NON_ECT = 0x0,
    CXPLAT_ECN_ECT_1   = 0x1,
    CXPLAT_ECN_ECT_0   = 0x2,
    CXPLAT_ECN_CE      = 0x3

} CXPLAT_ECN_TYPE;




typedef enum CXPLAT_DSCP_TYPE {

    CXPLAT_DSCP_CS0 = 0,
    CXPLAT_DSCP_LE  = 1,
    CXPLAT_DSCP_CS1 = 8,
    CXPLAT_DSCP_CS2 = 16,
    CXPLAT_DSCP_CS3 = 24,
    CXPLAT_DSCP_CS4 = 32,
    CXPLAT_DSCP_CS5 = 40,
    CXPLAT_DSCP_EF  = 46,

} CXPLAT_DSCP_TYPE;




#define CXPLAT_ECN_FROM_TOS(ToS) (CXPLAT_ECN_TYPE)((ToS) & 0x3)




#define CXPLAT_DSCP_FROM_TOS(ToS) (uint8_t)((ToS) >> 2)





#define CXPLAT_MAX_DSCP 63




#define CXPLAT_MAX_MTU 1500





#define MAX_UDP_PAYLOAD_LENGTH (CXPLAT_MAX_MTU - CXPLAT_MIN_IPV4_HEADER_SIZE - CXPLAT_UDP_HEADER_SIZE)








QUIC_INLINE
uint16_t
MaxUdpPayloadSizeFromMTU(
    _In_ uint16_t Mtu
    )
{
    return  Mtu - CXPLAT_MIN_IPV4_HEADER_SIZE - CXPLAT_UDP_HEADER_SIZE;
}





QUIC_INLINE
uint16_t
MaxUdpPayloadSizeForFamily(
    _In_ QUIC_ADDRESS_FAMILY Family,
    _In_ uint16_t Mtu
    )
{
    return Family == QUIC_ADDRESS_FAMILY_INET ?
        Mtu - CXPLAT_MIN_IPV4_HEADER_SIZE - CXPLAT_UDP_HEADER_SIZE :
        Mtu - CXPLAT_MIN_IPV6_HEADER_SIZE - CXPLAT_UDP_HEADER_SIZE;
}





QUIC_INLINE
uint16_t
PacketSizeFromUdpPayloadSize(
    _In_ QUIC_ADDRESS_FAMILY Family,
    _In_ uint16_t UdpPayloadSize
    )
{
    uint32_t PayloadSize = Family == QUIC_ADDRESS_FAMILY_INET ?
        UdpPayloadSize + CXPLAT_MIN_IPV4_HEADER_SIZE + CXPLAT_UDP_HEADER_SIZE :
        UdpPayloadSize + CXPLAT_MIN_IPV6_HEADER_SIZE + CXPLAT_UDP_HEADER_SIZE;
    if (PayloadSize > UINT16_MAX) {
        PayloadSize = UINT16_MAX;
    }
    return (uint16_t)PayloadSize;
}




typedef struct CXPLAT_DATAPATH CXPLAT_DATAPATH;
typedef struct CXPLAT_DATAPATH_RAW CXPLAT_DATAPATH_RAW;




typedef struct CXPLAT_SOCKET CXPLAT_SOCKET;




typedef struct CXPLAT_SEND_DATA CXPLAT_SEND_DATA;




typedef struct QUIC_BUFFER QUIC_BUFFER;

typedef enum CXPLAT_ROUTE_STATE {
    RouteUnresolved,
    RouteResolving,
    RouteSuspected,
    RouteResolved,
} CXPLAT_ROUTE_STATE;

typedef struct CXPLAT_RAW_TCP_STATE {
    BOOLEAN Syncd;



    uint32_t AckNumber;
    uint32_t SequenceNumber;
} CXPLAT_RAW_TCP_STATE;





typedef struct CXPLAT_QUEUE CXPLAT_QUEUE;




typedef struct CXPLAT_ROUTE {

    CXPLAT_QUEUE* Queue;

    QUIC_ADDR RemoteAddress;
    QUIC_ADDR LocalAddress;

    uint8_t LocalLinkLayerAddress[6];
    uint8_t NextHopLinkLayerAddress[6];

    uint16_t DatapathType: 15;
    uint8_t UseQTIP: 1;





    CXPLAT_ROUTE_STATE State;
    CXPLAT_RAW_TCP_STATE TcpState;

} CXPLAT_ROUTE;




typedef struct CXPLAT_RECV_DATA {




    struct CXPLAT_RECV_DATA* Next;




    CXPLAT_ROUTE* Route;




    _Field_size_(BufferLength)
    uint8_t* Buffer;




    uint16_t BufferLength;




    uint16_t PartitionIndex;





    uint8_t TypeOfService;




    uint8_t HopLimitTTL;




    uint16_t Allocated : 1;
    uint16_t QueuedOnConnection : 1;
    uint16_t DatapathType : 2;
    uint16_t Reserved : 4;
    uint16_t ReservedEx : 8;






} CXPLAT_RECV_DATA;





typedef enum CXPLAT_QEO_OPERATION {
    CXPLAT_QEO_OPERATION_ADD,
    CXPLAT_QEO_OPERATION_REMOVE,
} CXPLAT_QEO_OPERATION;

typedef enum CXPLAT_QEO_DIRECTION {
    CXPLAT_QEO_DIRECTION_TRANSMIT,
    CXPLAT_QEO_DIRECTION_RECEIVE,
} CXPLAT_QEO_DIRECTION;

typedef enum CXPLAT_QEO_DECRYPT_FAILURE_ACTION {
    CXPLAT_QEO_DECRYPT_FAILURE_ACTION_DROP,
    CXPLAT_QEO_DECRYPT_FAILURE_ACTION_CONTINUE,
} CXPLAT_QEO_DECRYPT_FAILURE_ACTION;

typedef enum CXPLAT_QEO_CIPHER_TYPE {
    CXPLAT_QEO_CIPHER_TYPE_AEAD_AES_128_GCM,
    CXPLAT_QEO_CIPHER_TYPE_AEAD_AES_256_GCM,
    CXPLAT_QEO_CIPHER_TYPE_AEAD_CHACHA20_POLY1305,
    CXPLAT_QEO_CIPHER_TYPE_AEAD_AES_128_CCM,
} CXPLAT_QEO_CIPHER_TYPE;

typedef struct CXPLAT_QEO_CONNECTION {
    uint32_t Operation            : 1;
    uint32_t Direction            : 1;
    uint32_t DecryptFailureAction : 1;
    uint32_t KeyPhase             : 1;
    uint32_t RESERVED             : 12;
    uint32_t CipherType           : 16;
    uint64_t NextPacketNumber;
    QUIC_ADDR Address;
    uint8_t ConnectionIdLength;
    uint8_t ConnectionId[20];
    uint8_t PayloadKey[32];
    uint8_t HeaderKey[32];
    uint8_t PayloadIv[12];
} CXPLAT_QEO_CONNECTION;







typedef
_IRQL_requires_max_(DISPATCH_LEVEL)
_Function_class_(CXPLAT_DATAPATH_ACCEPT_CALLBACK)
QUIC_STATUS
(CXPLAT_DATAPATH_ACCEPT_CALLBACK)(
    _In_ CXPLAT_SOCKET* ListenerSocket,
    _In_ void* ListenerContext,
    _In_ CXPLAT_SOCKET* AcceptSocket,
    _Out_ void** AcceptClientContext
    );

typedef CXPLAT_DATAPATH_ACCEPT_CALLBACK *CXPLAT_DATAPATH_ACCEPT_CALLBACK_HANDLER;




typedef
_IRQL_requires_max_(DISPATCH_LEVEL)
_Function_class_(CXPLAT_DATAPATH_CONNECT_CALLBACK)
void
(CXPLAT_DATAPATH_CONNECT_CALLBACK)(
    _In_ CXPLAT_SOCKET* Socket,
    _In_ void* Context,
    _In_ BOOLEAN Connected
    );

typedef CXPLAT_DATAPATH_CONNECT_CALLBACK *CXPLAT_DATAPATH_CONNECT_CALLBACK_HANDLER;




typedef
_IRQL_requires_max_(DISPATCH_LEVEL)
_Function_class_(CXPLAT_DATAPATH_SEND_COMPLETE_CALLBACK)
void
(CXPLAT_DATAPATH_SEND_COMPLETE_CALLBACK)(
    _In_ CXPLAT_SOCKET* Socket,
    _In_ void* Context,
    _In_ QUIC_STATUS Status,
    _In_ uint32_t ByteCount
    );

typedef CXPLAT_DATAPATH_SEND_COMPLETE_CALLBACK *CXPLAT_DATAPATH_SEND_COMPLETE_CALLBACK_HANDLER;




typedef
_IRQL_requires_max_(DISPATCH_LEVEL)
_Function_class_(CXPLAT_DATAPATH_RECEIVE_CALLBACK)
void
(CXPLAT_DATAPATH_RECEIVE_CALLBACK)(
    _In_ CXPLAT_SOCKET* Socket,
    _In_ void* Context,
    _In_ CXPLAT_RECV_DATA* RecvDataChain
    );

typedef CXPLAT_DATAPATH_RECEIVE_CALLBACK *CXPLAT_DATAPATH_RECEIVE_CALLBACK_HANDLER;




typedef
_IRQL_requires_max_(DISPATCH_LEVEL)
_Function_class_(CXPLAT_DATAPATH_UNREACHABLE_CALLBACK)
void
(CXPLAT_DATAPATH_UNREACHABLE_CALLBACK)(
    _In_ CXPLAT_SOCKET* Socket,
    _In_ void* Context,
    _In_ const QUIC_ADDR* RemoteAddress
    );

typedef CXPLAT_DATAPATH_UNREACHABLE_CALLBACK *CXPLAT_DATAPATH_UNREACHABLE_CALLBACK_HANDLER;




typedef struct CXPLAT_UDP_DATAPATH_CALLBACKS {

    CXPLAT_DATAPATH_RECEIVE_CALLBACK_HANDLER Receive;
    CXPLAT_DATAPATH_UNREACHABLE_CALLBACK_HANDLER Unreachable;

} CXPLAT_UDP_DATAPATH_CALLBACKS;




typedef struct CXPLAT_TCP_DATAPATH_CALLBACKS {

    CXPLAT_DATAPATH_ACCEPT_CALLBACK_HANDLER Accept;
    CXPLAT_DATAPATH_CONNECT_CALLBACK_HANDLER Connect;
    CXPLAT_DATAPATH_RECEIVE_CALLBACK_HANDLER Receive;
    CXPLAT_DATAPATH_SEND_COMPLETE_CALLBACK_HANDLER SendComplete;

} CXPLAT_TCP_DATAPATH_CALLBACKS;

typedef enum CXPLAT_DATAPATH_FEATURES {
    CXPLAT_DATAPATH_FEATURE_NONE               = 0x00000000,
    CXPLAT_DATAPATH_FEATURE_RECV_SIDE_SCALING  = 0x00000001,
    CXPLAT_DATAPATH_FEATURE_RECV_COALESCING    = 0x00000002,
    CXPLAT_DATAPATH_FEATURE_SEND_SEGMENTATION  = 0x00000004,
    CXPLAT_DATAPATH_FEATURE_LOCAL_PORT_SHARING = 0x00000008,
    CXPLAT_DATAPATH_FEATURE_PORT_RESERVATIONS  = 0x00000010,
    CXPLAT_DATAPATH_FEATURE_TCP                = 0x00000020,
    CXPLAT_DATAPATH_FEATURE_RAW                = 0x00000040,
    CXPLAT_DATAPATH_FEATURE_TTL                = 0x00000080,
    CXPLAT_DATAPATH_FEATURE_SEND_DSCP          = 0x00000100,
    CXPLAT_DATAPATH_FEATURE_RECV_DSCP          = 0x00000200,
} CXPLAT_DATAPATH_FEATURES;

DEFINE_ENUM_FLAG_OPERATORS(CXPLAT_DATAPATH_FEATURES)

typedef enum CXPLAT_SOCKET_FLAGS {
    CXPLAT_SOCKET_FLAG_NONE         = 0x00000000,
    CXPLAT_SOCKET_FLAG_PCP          = 0x00000001,
    CXPLAT_SOCKET_FLAG_SHARE        = 0x00000002,
    CXPLAT_SOCKET_SERVER_OWNED      = 0x00000004,
    CXPLAT_SOCKET_FLAG_XDP          = 0x00000008,
    CXPLAT_SOCKET_FLAG_QTIP         = 0x00000010,
    CXPLAT_SOCKET_FLAG_PARTITIONED  = 0x00000020,
} CXPLAT_SOCKET_FLAGS;

DEFINE_ENUM_FLAG_OPERATORS(CXPLAT_SOCKET_FLAGS)




typedef
_IRQL_requires_max_(DISPATCH_LEVEL)
_Function_class_(CXPLAT_DATAPATH_SEND_COMPLETE)
void
(CXPLAT_DATAPATH_SEND_COMPLETE)(
    _In_ CXPLAT_SOCKET* Socket,
    _In_ void* ClientContext,
    _In_ QUIC_STATUS CompletionStatus,
    _In_ uint32_t NumBytesSent
    );

typedef CXPLAT_DATAPATH_SEND_COMPLETE *CXPLAT_DATAPATH_SEND_COMPLETE_HANDLER;

typedef struct CXPLAT_XDP_MAP_CONFIG {
    uint32_t InterfaceIndex;
    QUIC_XDP_MAP_HANDLE MapHandle;
} CXPLAT_XDP_MAP_CONFIG;

typedef struct CXPLAT_DATAPATH_INIT_CONFIG {





    BOOLEAN EnableDscpOnRecv;

    _Field_size_(XdpMapConfigCount)
    const CXPLAT_XDP_MAP_CONFIG* XdpMapConfigs;
    uint32_t XdpMapConfigCount;
} CXPLAT_DATAPATH_INIT_CONFIG;




_IRQL_requires_max_(PASSIVE_LEVEL)
QUIC_STATUS
CxPlatDataPathInitialize(
    _In_ uint32_t ClientRecvContextLength,
    _In_opt_ const CXPLAT_UDP_DATAPATH_CALLBACKS* UdpCallbacks,
    _In_opt_ const CXPLAT_TCP_DATAPATH_CALLBACKS* TcpCallbacks,
    _In_ CXPLAT_WORKER_POOL* WorkerPool,
    _In_ CXPLAT_DATAPATH_INIT_CONFIG* InitConfig,
    _Out_ CXPLAT_DATAPATH** NewDatapath
    );




_IRQL_requires_max_(PASSIVE_LEVEL)
void
CxPlatDataPathUninitialize(
    _In_ CXPLAT_DATAPATH* Datapath
    );




_IRQL_requires_max_(PASSIVE_LEVEL)
uint32_t
CxPlatDataPathGetXdpRuleCount(
    _In_ CXPLAT_DATAPATH* Datapath
    );




_IRQL_requires_max_(PASSIVE_LEVEL)
void
CxPlatDataPathUpdatePollingIdleTimeout(
    _In_ CXPLAT_DATAPATH* Datapath,
    _In_ uint32_t PollingIdleTimeoutUs
    );





_IRQL_requires_max_(DISPATCH_LEVEL)
CXPLAT_DATAPATH_FEATURES
CxPlatDataPathGetSupportedFeatures(
    _In_ CXPLAT_DATAPATH* Datapath,
    _In_ CXPLAT_SOCKET_FLAGS SocketFlags
    );




_IRQL_requires_max_(DISPATCH_LEVEL)
BOOLEAN
CxPlatDataPathIsPaddingPreferred(
    _In_ CXPLAT_DATAPATH* Datapath,
    _In_ CXPLAT_SEND_DATA* SendData
    );




_IRQL_requires_max_(PASSIVE_LEVEL)
QUIC_STATUS
CxPlatDataPathResolveAddress(
    _In_ CXPLAT_DATAPATH* Datapath,
    _In_z_ const char* HostName,
    _Inout_ QUIC_ADDR* Address
    );




typedef enum CXPLAT_OPERATION_STATUS {
    CXPLAT_OPERATION_STATUS_UP = 1,
    CXPLAT_OPERATION_STATUS_DOWN,
    CXPLAT_OPERATION_STATUS_TESTING,
    CXPLAT_OPERATION_STATUS_UNKNOWN,
    CXPLAT_OPERATION_STATUS_DORMANT,
    CXPLAT_OPERATION_STATUS_NOT_PRESENT,
    CXPLAT_OPERATION_STATUS_LOWER_LAYER_DOWN
} CXPLAT_OPERATION_STATUS;

#define CXPLAT_IF_TYPE_SOFTWARE_LOOPBACK    24

typedef struct CXPLAT_ADAPTER_ADDRESS {
    QUIC_ADDR Address;
    uint32_t InterfaceIndex;
    uint16_t InterfaceType;
    CXPLAT_OPERATION_STATUS OperationStatus;
} CXPLAT_ADAPTER_ADDRESS;




_IRQL_requires_max_(PASSIVE_LEVEL)
_Success_(QUIC_SUCCEEDED(return))
QUIC_STATUS
CxPlatDataPathGetLocalAddresses(
    _In_ CXPLAT_DATAPATH* Datapath,
    _Outptr_ _At_(*Addresses, __drv_allocatesMem(Mem))
        CXPLAT_ADAPTER_ADDRESS** Addresses,
    _Out_ uint32_t* AddressesCount
    );





_IRQL_requires_max_(PASSIVE_LEVEL)
QUIC_STATUS
CxPlatDataPathGetLocalAddressForRemote(
    _In_ const QUIC_ADDR* RemoteAddress,
    _Out_ QUIC_ADDR* LocalAddress
    );




_IRQL_requires_max_(PASSIVE_LEVEL)
_Success_(QUIC_SUCCEEDED(return))
QUIC_STATUS
CxPlatDataPathGetGatewayAddresses(
    _In_ CXPLAT_DATAPATH* Datapath,
    _Outptr_ _At_(*GatewayAddresses, __drv_allocatesMem(Mem))
        QUIC_ADDR** GatewayAddresses,
    _Out_ uint32_t* GatewayAddressesCount
    );













typedef struct CXPLAT_UDP_CONFIG {
    const QUIC_ADDR* LocalAddress;
    const QUIC_ADDR* RemoteAddress;
    CXPLAT_SOCKET_FLAGS Flags;
    uint32_t InterfaceIndex;
    uint16_t PartitionIndex;
    void* CallbackContext;
#ifdef QUIC_COMPARTMENT_ID
    QUIC_COMPARTMENT_ID CompartmentId;
#endif
#ifdef QUIC_OWNING_PROCESS
    QUIC_PROCESS OwningProcess;
#endif


    uint8_t CibirIdLength;
    uint8_t CibirIdOffsetSrc;
    uint8_t CibirIdOffsetDst;
    uint8_t CibirId[6];
} CXPLAT_UDP_CONFIG;




QUIC_INLINE
uint64_t
QuicCibirIdToUint64(
    _In_reads_(Length) const uint8_t* Id,
    _In_ uint8_t Length
    )
{
    CXPLAT_DBG_ASSERT(Length <= 8);
    uint64_t Value = 0;
    for (uint8_t i = 0; i < Length; ++i) {
        Value = (Value << 8) | Id[i];
    }
    return Value;
}






_IRQL_requires_max_(PASSIVE_LEVEL)
QUIC_STATUS
CxPlatSocketCreateUdp(
    _In_ CXPLAT_DATAPATH* Datapath,
    _In_ const CXPLAT_UDP_CONFIG* Config,
    _Out_ CXPLAT_SOCKET** Socket
    );






_IRQL_requires_max_(PASSIVE_LEVEL)
QUIC_STATUS
CxPlatSocketCreateTcp(
    _In_ CXPLAT_DATAPATH* Datapath,
    _In_opt_ const QUIC_ADDR* LocalAddress,
    _In_ const QUIC_ADDR* RemoteAddress,
    _In_opt_ void* CallbackContext,
    _Out_ CXPLAT_SOCKET** Socket
    );





_IRQL_requires_max_(PASSIVE_LEVEL)
QUIC_STATUS
CxPlatSocketCreateTcpListener(
    _In_ CXPLAT_DATAPATH* Datapath,
    _In_opt_ const QUIC_ADDR* LocalAddress,
    _In_opt_ void* CallbackContext,
    _Out_ CXPLAT_SOCKET** Socket
    );






_IRQL_requires_max_(PASSIVE_LEVEL)
void
CxPlatSocketDelete(
    _In_ CXPLAT_SOCKET* Socket
    );




_IRQL_requires_max_(PASSIVE_LEVEL)
QUIC_STATUS
CxPlatSocketUpdateQeo(
    _In_ CXPLAT_SOCKET* Socket,
    _In_reads_(OffloadCount)
        const CXPLAT_QEO_CONNECTION* Offloads,
    _In_ uint32_t OffloadCount
    );




_IRQL_requires_max_(DISPATCH_LEVEL)
BOOLEAN
CxPlatSocketGetQtipEnabled(
    _In_ CXPLAT_SOCKET* Socket
    );




_IRQL_requires_max_(DISPATCH_LEVEL)
uint16_t
CxPlatSocketGetLocalMtu(
    _In_ CXPLAT_SOCKET* Socket,
    _In_ CXPLAT_ROUTE* Route
    );




_IRQL_requires_max_(DISPATCH_LEVEL)
void
CxPlatSocketGetLocalAddress(
    _In_ CXPLAT_SOCKET* Socket,
    _Out_ QUIC_ADDR* Address
    );





_IRQL_requires_max_(DISPATCH_LEVEL)
void
CxPlatSocketGetRemoteAddress(
    _In_ CXPLAT_SOCKET* Socket,
    _Out_ QUIC_ADDR* Address
    );




_IRQL_requires_max_(DISPATCH_LEVEL)
BOOLEAN
CxPlatSocketRawSocketAvailable(
    _In_ CXPLAT_SOCKET* Socket
    );





_IRQL_requires_max_(DISPATCH_LEVEL)
void
CxPlatRecvDataReturn(
    _In_opt_ CXPLAT_RECV_DATA* RecvDataChain
    );

typedef enum CXPLAT_SEND_FLAGS {
    CXPLAT_SEND_FLAGS_NONE = 0,
    CXPLAT_SEND_FLAGS_MAX_THROUGHPUT = 1,
} CXPLAT_SEND_FLAGS;

typedef struct CXPLAT_SEND_CONFIG {
    CXPLAT_ROUTE* Route;
    uint16_t MaxPacketSize;
    uint8_t ECN;
    uint8_t Flags;
    uint8_t DSCP;
} CXPLAT_SEND_CONFIG;





_IRQL_requires_max_(DISPATCH_LEVEL)
_Success_(return != NULL)
CXPLAT_SEND_DATA*
CxPlatSendDataAlloc(
    _In_ CXPLAT_SOCKET* Socket,
    _Inout_ CXPLAT_SEND_CONFIG* Config
    );




_IRQL_requires_max_(DISPATCH_LEVEL)
void
CxPlatSendDataFree(
    _In_ CXPLAT_SEND_DATA* SendData
    );




_IRQL_requires_max_(DISPATCH_LEVEL)
_Success_(return != NULL)
QUIC_BUFFER*
CxPlatSendDataAllocBuffer(
    _In_ CXPLAT_SEND_DATA* SendData,
    _In_ uint16_t MaxBufferLength
    );




_IRQL_requires_max_(DISPATCH_LEVEL)
void
CxPlatSendDataFreeBuffer(
    _In_ CXPLAT_SEND_DATA* SendData,
    _In_ QUIC_BUFFER* Buffer
    );




_IRQL_requires_max_(DISPATCH_LEVEL)
BOOLEAN
CxPlatSendDataIsFull(
    _In_ CXPLAT_SEND_DATA* SendData
    );




_IRQL_requires_max_(DISPATCH_LEVEL)
void
CxPlatSocketSend(
    _In_ CXPLAT_SOCKET* Socket,
    _In_ const CXPLAT_ROUTE* Route,
    _In_ CXPLAT_SEND_DATA* SendData
    );

typedef struct CXPLAT_TCP_STATISTICS {
    uint32_t Mss;
    uint64_t ConnectionTimeMs;
    BOOLEAN TimestampsEnabled;
    uint32_t RttUs;
    uint32_t MinRttUs;
    uint32_t BytesInFlight;
    uint32_t Cwnd;
    uint32_t SndWnd;
    uint32_t RcvWnd;
    uint32_t RcvBuf;
    uint64_t BytesOut;
    uint64_t BytesIn;
    uint32_t BytesReordered;
    uint32_t BytesRetrans;
    uint32_t FastRetrans;
    uint32_t DupAcksIn;
    uint32_t TimeoutEpisodes;
    uint8_t SynRetrans;
    uint32_t SndLimTransRwin;
    uint32_t SndLimTimeRwin;
    uint64_t SndLimBytesRwin;
    uint32_t SndLimTransCwnd;
    uint32_t SndLimTimeCwnd;
    uint64_t SndLimBytesCwnd;
    uint32_t SndLimTransSnd;
    uint32_t SndLimTimeSnd;
    uint64_t SndLimBytesSnd;
} CXPLAT_TCP_STATISTICS;




_IRQL_requires_max_(DISPATCH_LEVEL)
QUIC_STATUS
CxPlatSocketGetTcpStatistics(
    _In_ CXPLAT_SOCKET* Socket,
    _Out_ CXPLAT_TCP_STATISTICS* Statistics
    );




typedef
_IRQL_requires_max_(DISPATCH_LEVEL)
_Function_class_(CXPLAT_ROUTE_RESOLUTION_CALLBACK)
void
(CXPLAT_ROUTE_RESOLUTION_CALLBACK)(
    _Inout_ void* Context,
    _When_(Succeeded == FALSE, _Reserved_)
    _When_(Succeeded == TRUE, _In_reads_bytes_(6))
        const uint8_t* PhysicalAddress,
    _In_ uint32_t PathId,
    _In_ BOOLEAN Succeeded
    );

typedef CXPLAT_ROUTE_RESOLUTION_CALLBACK *CXPLAT_ROUTE_RESOLUTION_CALLBACK_HANDLER;
typedef struct QUIC_CONNECTION QUIC_CONNECTION;




void
CxPlatResolveRouteComplete(
    _In_ void* Context,
    _Inout_ CXPLAT_ROUTE* Route,
    _In_reads_bytes_(6) const uint8_t* PhysicalAddress,
    _In_ uint32_t PathId
    );




_IRQL_requires_max_(PASSIVE_LEVEL)
QUIC_STATUS
CxPlatResolveRoute(
    _In_ CXPLAT_SOCKET* Socket,
    _Inout_ CXPLAT_ROUTE* Route,
    _In_ uint32_t PathId,
    _In_ void* Context,
    _In_ CXPLAT_ROUTE_RESOLUTION_CALLBACK_HANDLER Callback
    );

_IRQL_requires_max_(PASSIVE_LEVEL)
void
CxPlatUpdateRoute(
    _Inout_ CXPLAT_ROUTE* DstRoute,
    _In_ CXPLAT_ROUTE* SrcRoute
    );




typedef enum CXPLAT_RSS_HASH_TYPE {
    CXPLAT_RSS_HASH_TYPE_IPV4        = 0x001,
    CXPLAT_RSS_HASH_TYPE_TCP_IPV4    = 0x002,
    CXPLAT_RSS_HASH_TYPE_UDP_IPV4    = 0x004,
    CXPLAT_RSS_HASH_TYPE_IPV6        = 0x008,
    CXPLAT_RSS_HASH_TYPE_TCP_IPV6    = 0x010,
    CXPLAT_RSS_HASH_TYPE_UDP_IPV6    = 0x020,
    CXPLAT_RSS_HASH_TYPE_IPV6_EX     = 0x040,
    CXPLAT_RSS_HASH_TYPE_TCP_IPV6_EX = 0x080,
    CXPLAT_RSS_HASH_TYPE_UDP_IPV6_EX = 0x100
} CXPLAT_RSS_HASH_TYPE;

DEFINE_ENUM_FLAG_OPERATORS(CXPLAT_RSS_HASH_TYPE)

typedef struct CXPLAT_RSS_CONFIG {
    CXPLAT_RSS_HASH_TYPE HashTypes;
    uint32_t RssSecretKeyLength;
    uint32_t RssIndirectionTableCount;
    _Field_size_bytes_(RssSecretKeyLength)
    uint8_t* RssSecretKey;
    _Field_size_(RssIndirectionTableCount)
    uint32_t* RssIndirectionTable;
} CXPLAT_RSS_CONFIG;

_IRQL_requires_max_(PASSIVE_LEVEL)
QUIC_STATUS
CxPlatDataPathRssConfigGet(
    _In_ uint32_t InterfaceIndex,
    _Outptr_ _At_(*RssConfig, __drv_allocatesMem(Mem))
        CXPLAT_RSS_CONFIG** RssConfig
    );

_IRQL_requires_max_(PASSIVE_LEVEL)
void
CxPlatDataPathRssConfigFree(
    _In_ CXPLAT_RSS_CONFIG* RssConfig
    );

#if defined(__cplusplus)
}
#endif

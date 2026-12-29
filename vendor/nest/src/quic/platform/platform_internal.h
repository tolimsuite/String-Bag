#pragma once

#pragma warning(disable:28922)
#pragma warning(disable:26451)

#define QUIC_API_ENABLE_PREVIEW_FEATURES 1

#include "quic_platform.h"
#include "quic_datapath.h"
#include "quic_pcp.h"
#include "quic_storage.h"
#include "quic_tls.h"
#include "quic_versions.h"
#include "quic_trace.h"

#include "msquic.h"
#include "msquicp.h"


#include "quic_cert.h"

#ifdef QUIC_FUZZER
#include "msquic_fuzz.h"

#define QUIC_DISABLED_BY_FUZZER_START if (!MsQuicFuzzerContext.RedirectDataPath) {
#define QUIC_DISABLED_BY_FUZZER_END }

#else

#define QUIC_DISABLED_BY_FUZZER_START
#define QUIC_DISABLED_BY_FUZZER_END

#endif

typedef struct CXPLAT_DATAPATH_COMMON {



    CXPLAT_UDP_DATAPATH_CALLBACKS UdpHandlers;




    CXPLAT_TCP_DATAPATH_CALLBACKS TcpHandlers;




    CXPLAT_WORKER_POOL* WorkerPool;




    CXPLAT_DATAPATH_FEATURES Features;

    CXPLAT_DATAPATH_RAW* RawDataPath;
} CXPLAT_DATAPATH_COMMON;

typedef struct CXPLAT_SOCKET_COMMON {



    QUIC_ADDR LocalAddress;




    QUIC_ADDR RemoteAddress;




    CXPLAT_DATAPATH* Datapath;




    void *ClientContext;




    uint16_t Mtu;
} CXPLAT_SOCKET_COMMON;

typedef struct CXPLAT_SEND_DATA_COMMON {
    uint16_t DatapathType;




    uint8_t ECN;




    uint8_t DSCP;




    uint32_t TotalSize;




    uint16_t SegmentSize;
} CXPLAT_SEND_DATA_COMMON;

typedef enum CXPLAT_DATAPATH_TYPE {
    CXPLAT_DATAPATH_TYPE_UNKNOWN = 0,
    CXPLAT_DATAPATH_TYPE_NORMAL,
    CXPLAT_DATAPATH_TYPE_RAW,
} CXPLAT_DATAPATH_TYPE;

typedef enum CXPLAT_SOCKET_TYPE {
    CXPLAT_SOCKET_UDP             = 0,
    CXPLAT_SOCKET_TCP_LISTENER    = 1,
    CXPLAT_SOCKET_TCP             = 2,
    CXPLAT_SOCKET_TCP_SERVER      = 3
} CXPLAT_SOCKET_TYPE;

#define DatapathType(SendData) ((CXPLAT_SEND_DATA_COMMON*)(SendData))->DatapathType

#ifdef _KERNEL_MODE

#define CXPLAT_BASE_REG_PATH L"\\Registry\\Machine\\System\\CurrentControlSet\\Services\\MsQuic\\Parameters\\"

#define SOCKET PWSK_SOCKET
#define INVALID_SOCKET NULL

typedef struct CX_PLATFORM {




    BCRYPT_ALG_HANDLE RngAlgorithm;




    DWORD dwBuildNumber;

#ifdef DEBUG




    int32_t AllocFailDenominator;




    long AllocCounter;
#endif

} CX_PLATFORM;

typedef struct _WSK_DATAGRAM_SOCKET {
    const WSK_PROVIDER_DATAGRAM_DISPATCH* Dispatch;
} WSK_DATAGRAM_SOCKET, * PWSK_DATAGRAM_SOCKET;




typedef struct CXPLAT_SOCKET {
    CXPLAT_SOCKET_COMMON;




    BOOLEAN Connected : 1;




    BOOLEAN PcpBinding : 1;




    union {
        PWSK_SOCKET Socket;
        PWSK_DATAGRAM_SOCKET DgrmSocket;
    };




    CXPLAT_EVENT WskCompletionEvent;




    union {
        IRP Irp;
        UCHAR IrpBuffer[sizeof(IRP) + sizeof(IO_STACK_LOCATION)];
    };

    uint8_t ReserveAuxTcpSockForQtip : 1;




    uint8_t HasFixedRemoteAddress : 1;

    uint8_t RawSocketAvailable : 1;

    uint8_t SkipCreatingOsSockets : 1;

    CXPLAT_RUNDOWN_REF Rundown[0];

} CXPLAT_SOCKET;




typedef struct CXPLAT_DATAPATH_PROC_CONTEXT {




    CXPLAT_POOL SendDataPool;




    CXPLAT_POOL SendBufferPool;





    CXPLAT_POOL LargeSendBufferPool;






    CXPLAT_POOL RecvDatagramPools[2];




    CXPLAT_POOL RecvBufferPools[2];

    int64_t OutstandingPendingBytes;

} CXPLAT_DATAPATH_PROC_CONTEXT;





typedef struct CXPLAT_DATAPATH {
    CXPLAT_DATAPATH_COMMON;




    WSK_REGISTRATION WskRegistration;
    WSK_PROVIDER_NPI WskProviderNpi;
    WSK_CLIENT_DATAGRAM_DISPATCH WskDispatch;




    uint32_t ClientRecvDataLength;





    uint32_t DatagramStride;




    uint32_t ProcCount;

    uint8_t ReserveAuxTcpSockForQtip : 1;




    CXPLAT_DATAPATH_PROC_CONTEXT ProcContexts[0];

} CXPLAT_DATAPATH;

#ifndef htonl
#define htonl _byteswap_ulong
#endif

#elif _WIN32

#pragma warning(push)
#pragma warning(disable:6385)
#pragma warning(disable:6101)
#include <ws2tcpip.h>
#include <mstcpip.h>
#pragma warning(pop)

#include <mswsock.h>

#if DEBUG
#include <crtdbg.h>
#endif

#define CXPLAT_BASE_REG_PATH "System\\CurrentControlSet\\Services\\MsQuic\\Parameters\\"

typedef struct CX_PLATFORM {




    HANDLE Heap;




    DWORD dwBuildNumber;

#ifdef DEBUG




    int32_t AllocFailDenominator;




    long AllocCounter;
#endif

} CX_PLATFORM;





typedef struct QUIC_CACHEALIGN CXPLAT_DATAPATH_PROC {




    CXPLAT_DATAPATH* Datapath;




    CXPLAT_EVENTQ* EventQ;




    CXPLAT_REF_COUNT RefCount;




    uint16_t PartitionIndex;




    uint8_t Uninitialized : 1;




    CXPLAT_POOL SendDataPool;




    CXPLAT_POOL SendBufferPool;





    CXPLAT_POOL LargeSendBufferPool;





    CXPLAT_POOL_EX RecvDatagramPool;

} CXPLAT_DATAPATH_PARTITION;




typedef struct QUIC_CACHEALIGN CXPLAT_SOCKET_PROC {



    CXPLAT_REF_COUNT RefCount;




    CXPLAT_SQE IoSqe;




    CXPLAT_DATAPATH_PARTITION* DatapathProc;




    CXPLAT_SOCKET* Parent;




    SOCKET Socket;




    CXPLAT_RUNDOWN_REF RundownRef;




    BOOLEAN IoStarted : 1;




    BOOLEAN RecvFailure : 1;




    uint8_t Uninitialized : 1;
    uint8_t Freed : 1;






    union {



    struct {
    CXPLAT_SOCKET* AcceptSocket;
    char AcceptAddrSpace[
        sizeof(SOCKADDR_INET) + 16 +
        sizeof(SOCKADDR_INET) + 16
        ];
    };
    };
} CXPLAT_SOCKET_PROC;




typedef struct CXPLAT_DATAPATH {
    CXPLAT_DATAPATH_COMMON;




    LPFN_ACCEPTEX AcceptEx;




    LPFN_CONNECTEX ConnectEx;




    LPFN_WSASENDMSG WSASendMsg;




    LPFN_WSARECVMSG WSARecvMsg;




    CXPLAT_REF_COUNT RefCount;





    uint32_t DatagramStride;





    uint32_t RecvPayloadOffset;




    uint16_t PartitionCount;




    uint8_t MaxSendBatchSize;




    uint8_t Uninitialized : 1;
    uint8_t Freed : 1;

    uint8_t ReserveAuxTcpSockForQtip : 1;




    CXPLAT_DATAPATH_PARTITION Partitions[0];

} CXPLAT_DATAPATH;




typedef struct CXPLAT_SOCKET {
    CXPLAT_SOCKET_COMMON;




    CXPLAT_REF_COUNT RefCount;




    uint32_t RecvBufLen;




    BOOLEAN Connected : 1;




    uint8_t Type : 2;





    uint16_t NumPerProcessorSockets : 1;




    uint8_t HasFixedRemoteAddress : 1;




    uint8_t PcpBinding : 1;







    uint8_t ReserveAuxTcpSockForQtip : 1;

    uint8_t RawSocketAvailable : 1;

    uint8_t SkipCreatingOsSockets : 1;




    LONG DisconnectIndicated;




    uint8_t Uninitialized;
    uint8_t Freed;




    CXPLAT_SOCKET_PROC PerProcSockets[0];

} CXPLAT_SOCKET;

#elif defined(CX_PLATFORM_LINUX) || defined(CX_PLATFORM_DARWIN)

typedef struct CX_PLATFORM {

    void* Reserved;

#ifdef DEBUG




    int32_t AllocFailDenominator;




    long AllocCounter;
#endif

} CX_PLATFORM;

#define IS_LOOPBACK(Address) ((Address.Ip.sa_family == QUIC_ADDRESS_FAMILY_INET &&        \
                               Address.Ipv4.sin_addr.s_addr == htonl(INADDR_LOOPBACK)) || \
                              (Address.Ip.sa_family == QUIC_ADDRESS_FAMILY_INET6 &&       \
                               IN6_IS_ADDR_LOOPBACK(&Address.Ipv6.sin6_addr)))

#else

#error "Unsupported Platform"

#endif

#pragma warning(disable:4204)
#pragma warning(disable:4200)




extern CX_PLATFORM CxPlatform;




CXPLAT_DATAPATH_RECEIVE_CALLBACK CxPlatPcpRecvCallback;

#if _WIN32




QUIC_INLINE
void
CxPlatConvertToMappedV6(
    _In_ const QUIC_ADDR* InAddr,
    _Out_ QUIC_ADDR* OutAddr
    )
{
    if (InAddr->si_family == QUIC_ADDRESS_FAMILY_INET) {
        SCOPE_ID unspecified_scope = {0};
        IN6ADDR_SETV4MAPPED(
            &OutAddr->Ipv6,
            &InAddr->Ipv4.sin_addr,
            unspecified_scope,
            InAddr->Ipv4.sin_port);
    } else {
        *OutAddr = *InAddr;
    }
}





#pragma warning(push)
#pragma warning(disable: 6101)
QUIC_INLINE
void
CxPlatConvertFromMappedV6(
    _In_ const QUIC_ADDR* InAddr,
    _Out_ QUIC_ADDR* OutAddr
    )
{
    CXPLAT_DBG_ASSERT(InAddr->si_family == QUIC_ADDRESS_FAMILY_INET6);
    if (IN6_IS_ADDR_V4MAPPED(&InAddr->Ipv6.sin6_addr)) {
        OutAddr->si_family = QUIC_ADDRESS_FAMILY_INET;
        OutAddr->Ipv4.sin_port = InAddr->Ipv6.sin6_port;
        OutAddr->Ipv4.sin_addr =
            *(IN_ADDR UNALIGNED *)
            IN6_GET_ADDR_V4MAPPED(&InAddr->Ipv6.sin6_addr);
    } else if (OutAddr != InAddr) {
        *OutAddr = *InAddr;
    }
}
#pragma warning(pop)

#define IS_LOOPBACK(Address) ((Address.si_family == QUIC_ADDRESS_FAMILY_INET &&                \
                               IN4_IS_ADDR_LOOPBACK(&Address.Ipv4.sin_addr)) ||                \
                              (Address.si_family == QUIC_ADDRESS_FAMILY_INET6 &&               \
                               IN6_IS_ADDR_LOOPBACK(&Address.Ipv6.sin6_addr)))

#endif





QUIC_STATUS
CxPlatCryptInitialize(
    void
    );

void
CxPlatCryptUninitialize(
    void
    );





_IRQL_requires_max_(PASSIVE_LEVEL)
size_t
CxPlatDpRawGetDatapathSize(
    _In_ CXPLAT_WORKER_POOL* WorkerPool
    );

#if defined(CX_PLATFORM_LINUX)

typedef struct CXPLAT_DATAPATH_PARTITION CXPLAT_DATAPATH_PARTITION;

typedef struct CXPLAT_SOCKET_SQE {
    CXPLAT_SQE Sqe;
#ifdef CXPLAT_USE_IO_URING
    void* Context;
#endif
} CXPLAT_SOCKET_SQE;

#ifdef CXPLAT_USE_IO_URING

typedef enum CXPLAT_SOCKET_IO_TAG {
    IoTagShutdown,
    IoTagRecv,
    IoTagSend,
    IoTagMax
} CXPLAT_SOCKET_IO_TAG;

#endif




typedef struct QUIC_CACHEALIGN CXPLAT_SOCKET_CONTEXT {




    CXPLAT_SOCKET* Binding;




    CXPLAT_DATAPATH_PARTITION* DatapathPartition;




    int SocketFd;




    CXPLAT_SQE ShutdownSqe;




    CXPLAT_SOCKET_SQE IoSqe;




    CXPLAT_SQE FlushTxSqe;




    CXPLAT_LIST_ENTRY TxQueue;




    CXPLAT_LOCK TxQueueLock;




    CXPLAT_RUNDOWN_REF UpcallRundown;




    uint32_t IoCount;

#if defined(CXPLAT_USE_IO_URING) && defined(DEBUG)
    int64_t IoCountTags[IoTagMax];
#endif




    BOOLEAN SqeInitialized : 1;




    BOOLEAN IoStarted : 1;

#ifdef CXPLAT_USE_IO_URING
    struct {



        BOOLEAN Shutdown : 1;

#if DEBUG



        BOOLEAN MultiRecvStarted : 1;
#endif
    } LockedFlags;
#endif

#if DEBUG
    uint8_t Uninitialized : 1;
    uint8_t Freed : 1;
#endif

    CXPLAT_SOCKET* AcceptSocket;

} CXPLAT_SOCKET_CONTEXT;




typedef struct CXPLAT_SOCKET {
    CXPLAT_SOCKET_COMMON;




    CXPLAT_REF_COUNT RefCount;




    uint32_t RecvBufLen;




    BOOLEAN Connected : 1;




    uint8_t Type : 2;





    uint8_t NumPerProcessorSockets : 1;




    BOOLEAN HasFixedRemoteAddress : 1;




    BOOLEAN PcpBinding : 1;

    uint8_t ReserveAuxTcpSockForQtip : 1;

    uint8_t RawSocketAvailable : 1;

    uint8_t SkipCreatingOsSockets : 1;




    long DisconnectIndicated;

#if DEBUG
    uint8_t Uninitialized;
    uint8_t Freed;
#endif




    CXPLAT_SOCKET_CONTEXT SocketContexts[];

} CXPLAT_SOCKET;

typedef struct CXPLAT_REGISTERED_BUFFER_POOL {
    void* Ring;
    uint8_t* Buffers;
    uint32_t BufferSize;
    uint32_t TotalSize;
    CXPLAT_LOCK Lock;
} CXPLAT_REGISTERED_BUFFER_POOL;




typedef struct QUIC_CACHEALIGN CXPLAT_DATAPATH_PARTITION {




    CXPLAT_DATAPATH* Datapath;




    CXPLAT_EVENTQ* EventQ;




    CXPLAT_REF_COUNT RefCount;




    uint16_t PartitionIndex;

#if DEBUG
    uint8_t Uninitialized : 1;
#endif





    CXPLAT_POOL RecvBlockPool;

#ifdef CXPLAT_USE_IO_URING



    CXPLAT_REGISTERED_BUFFER_POOL RecvRegisteredBufferPool;
#endif





    CXPLAT_POOL SendBlockPool;

#ifdef CXPLAT_USE_IO_URING



    CXPLAT_REGISTERED_BUFFER_POOL SendRegisteredBufferPool;
#endif




    CXPLAT_THREAD_ID OwningThreadID;

} CXPLAT_DATAPATH_PARTITION;





typedef struct CXPLAT_DATAPATH {
    CXPLAT_DATAPATH_COMMON;




    CXPLAT_REF_COUNT RefCount;




    uint32_t PartitionCount;






    uint32_t SendDataSize;





    uint32_t SendIoVecCount;





    uint32_t RecvBlockStride;




    uint32_t RecvBlockBufferOffset;






    uint32_t RecvBlockSize;

#if DEBUG
    uint8_t Uninitialized : 1;
    uint8_t Freed : 1;
#endif

    uint8_t ReserveAuxTcpSockForQtip : 1;




    CXPLAT_DATAPATH_PARTITION Partitions[];

} CXPLAT_DATAPATH;

#endif

#if defined(CX_PLATFORM_LINUX) || _WIN32

typedef struct CXPLAT_SOCKET_RAW CXPLAT_SOCKET_RAW;

_IRQL_requires_max_(PASSIVE_LEVEL)
QUIC_STATUS
SocketCreateUdp(
    _In_ CXPLAT_DATAPATH* DataPath,
    _In_ const CXPLAT_UDP_CONFIG* Config,
    _Out_ CXPLAT_SOCKET** NewSocket
    );

_IRQL_requires_max_(PASSIVE_LEVEL)
QUIC_STATUS
SocketCreateTcp(
    _In_ CXPLAT_DATAPATH* Datapath,
    _In_opt_ const QUIC_ADDR* LocalAddress,
    _In_ const QUIC_ADDR* RemoteAddress,
    _In_opt_ void* CallbackContext,
    _Out_ CXPLAT_SOCKET** Socket
    );

_IRQL_requires_max_(PASSIVE_LEVEL)
QUIC_STATUS
SocketCreateTcpListener(
    _In_ CXPLAT_DATAPATH* Datapath,
    _In_opt_ const QUIC_ADDR* LocalAddress,
    _In_opt_ void* RecvCallbackContext,
    _Out_ CXPLAT_SOCKET** NewSocket
    );

_IRQL_requires_max_(PASSIVE_LEVEL)
void
SocketDelete(
    _In_ CXPLAT_SOCKET* Socket
    );

_IRQL_requires_max_(PASSIVE_LEVEL)
QUIC_STATUS
DataPathInitialize(
    _In_ uint32_t ClientRecvDataLength,
    _In_opt_ const CXPLAT_UDP_DATAPATH_CALLBACKS* UdpCallbacks,
    _In_opt_ const CXPLAT_TCP_DATAPATH_CALLBACKS* TcpCallbacks,
    _In_ CXPLAT_WORKER_POOL* WorkerPool,
    _In_ CXPLAT_DATAPATH_INIT_CONFIG* InitConfig,
    _Out_ CXPLAT_DATAPATH** NewDatapath
    );

_IRQL_requires_max_(PASSIVE_LEVEL)
void
DataPathUninitialize(
    _In_ CXPLAT_DATAPATH* Datapath
    );

_IRQL_requires_max_(PASSIVE_LEVEL)
void
DataPathUpdatePollingIdleTimeout(
    _In_ CXPLAT_DATAPATH* Datapath,
    _In_ uint32_t PollingIdleTimeoutUs
    );

_IRQL_requires_max_(DISPATCH_LEVEL)
CXPLAT_DATAPATH_FEATURES
DataPathGetSupportedFeatures(
    _In_ CXPLAT_DATAPATH* Datapath
    );

_IRQL_requires_max_(DISPATCH_LEVEL)
BOOLEAN
DataPathIsPaddingPreferred(
    _In_ CXPLAT_DATAPATH* Datapath
    );

_IRQL_requires_max_(DISPATCH_LEVEL)
void
RecvDataReturn(
    _In_ CXPLAT_RECV_DATA* RecvDataChain
    );

_IRQL_requires_max_(DISPATCH_LEVEL)
_Success_(return != NULL)
CXPLAT_SEND_DATA*
SendDataAlloc(
    _In_ CXPLAT_SOCKET* Socket,
    _Inout_ CXPLAT_SEND_CONFIG* Config
    );

_IRQL_requires_max_(DISPATCH_LEVEL)
void
SendDataFree(
    _In_ CXPLAT_SEND_DATA* SendData
    );

_IRQL_requires_max_(DISPATCH_LEVEL)
_Success_(return != NULL)
QUIC_BUFFER*
SendDataAllocBuffer(
    _In_ CXPLAT_SEND_DATA* SendData,
    _In_ uint16_t MaxBufferLength
    );

_IRQL_requires_max_(DISPATCH_LEVEL)
void
SendDataFreeBuffer(
    _In_ CXPLAT_SEND_DATA* SendData,
    _In_ QUIC_BUFFER* Buffer
    );

_IRQL_requires_max_(DISPATCH_LEVEL)
BOOLEAN
SendDataIsFull(
    _In_ CXPLAT_SEND_DATA* SendData
    );

_IRQL_requires_max_(DISPATCH_LEVEL)
void
SocketSend(
    _In_ CXPLAT_SOCKET* Socket,
    _In_ const CXPLAT_ROUTE* Route,
    _In_ CXPLAT_SEND_DATA* SendData
    );

CXPLAT_SOCKET*
CxPlatRawToSocket(
    _In_ CXPLAT_SOCKET_RAW* Socket
    );

CXPLAT_SOCKET_RAW*
CxPlatSocketToRaw(
    _In_ CXPLAT_SOCKET* Socketh
    );

uint32_t
CxPlatGetRawSocketSize(void);

_IRQL_requires_max_(PASSIVE_LEVEL)
QUIC_STATUS
RawSocketCreateUdp(
    _In_ CXPLAT_DATAPATH_RAW* DataPath,
    _In_ const CXPLAT_UDP_CONFIG* Config,
    _Inout_ CXPLAT_SOCKET_RAW* NewSocket
    );

_IRQL_requires_max_(PASSIVE_LEVEL)
void
RawSocketDelete(
    _In_ CXPLAT_SOCKET_RAW* Socket
    );

_IRQL_requires_max_(PASSIVE_LEVEL)
void
RawDataPathInitialize(
    _In_ uint32_t ClientRecvContextLength,
    _In_opt_ const CXPLAT_DATAPATH* ParentDataPath,
    _In_ CXPLAT_WORKER_POOL* WorkerPool,
    _In_ const CXPLAT_DATAPATH_INIT_CONFIG* InitConfig,
    _Outptr_result_maybenull_ CXPLAT_DATAPATH_RAW** DataPath
    );

_IRQL_requires_max_(PASSIVE_LEVEL)
void
RawDataPathUninitialize(
    _In_ CXPLAT_DATAPATH_RAW* Datapath
    );

_IRQL_requires_max_(PASSIVE_LEVEL)
void
RawDataPathUpdatePollingIdleTimeout(
    _In_ CXPLAT_DATAPATH_RAW* Datapath,
    _In_ uint32_t PollingIdleTimeoutUs
    );






_IRQL_requires_max_(PASSIVE_LEVEL)
QUIC_STATUS
CxPlatDpRawApplyMapConfigs(
    _In_ CXPLAT_DATAPATH_RAW* RawDataPath,
    _In_reads_(MapConfigCount) const CXPLAT_XDP_MAP_CONFIG* MapConfigs,
    _In_ uint32_t MapConfigCount
    );




_IRQL_requires_max_(PASSIVE_LEVEL)
void
CxPlatDpRawCleanupMapConfigs(
    _In_ CXPLAT_DATAPATH_RAW* RawDataPath
    );

_IRQL_requires_max_(DISPATCH_LEVEL)
CXPLAT_DATAPATH_FEATURES
RawDataPathGetSupportedFeatures(
    _In_ CXPLAT_DATAPATH_RAW* Datapath
    );

_IRQL_requires_max_(DISPATCH_LEVEL)
BOOLEAN
RawDataPathIsPaddingPreferred(
    _In_ CXPLAT_DATAPATH* Datapath
    );

BOOLEAN
CxPlatDpRawIsRawDatapathOnly(
    _In_opt_ const CXPLAT_DATAPATH_RAW* RawDataPath
    );

void
CxPlatDpRawEnableRawDatapathOnly(
    _In_ CXPLAT_DATAPATH_RAW* RawDataPath
    );




uint32_t
CxPlatDpRawGetTotalRuleCount(
    _In_ const CXPLAT_DATAPATH_RAW* RawDataPath
    );

_IRQL_requires_max_(PASSIVE_LEVEL)
QUIC_STATUS
RawSocketUpdateQeo(
    _In_ CXPLAT_SOCKET_RAW* Socket,
    _In_reads_(OffloadCount)
        const CXPLAT_QEO_CONNECTION* Offloads,
    _In_ uint32_t OffloadCount
    );

_IRQL_requires_max_(DISPATCH_LEVEL)
uint16_t
RawSocketGetLocalMtu(
    _In_ CXPLAT_ROUTE* Route
    );

_IRQL_requires_max_(DISPATCH_LEVEL)
void
RawRecvDataReturn(
    _In_ CXPLAT_RECV_DATA* RecvDataChain
    );

_IRQL_requires_max_(DISPATCH_LEVEL)
_Success_(return != NULL)
CXPLAT_SEND_DATA*
RawSendDataAlloc(
    _Inout_ CXPLAT_SEND_CONFIG* Config
    );

_IRQL_requires_max_(DISPATCH_LEVEL)
void
RawSendDataFree(
    _In_ CXPLAT_SEND_DATA* SendData
    );

_IRQL_requires_max_(DISPATCH_LEVEL)
_Success_(return != NULL)
QUIC_BUFFER*
RawSendDataAllocBuffer(
    _In_ CXPLAT_SEND_DATA* SendData,
    _In_ uint16_t MaxBufferLength
    );

_IRQL_requires_max_(DISPATCH_LEVEL)
void
RawSendDataFreeBuffer(
    _In_ CXPLAT_SEND_DATA* SendData,
    _In_ QUIC_BUFFER* Buffer
    );

_IRQL_requires_max_(DISPATCH_LEVEL)
BOOLEAN
RawSendDataIsFull(
    _In_ CXPLAT_SEND_DATA* SendData
    );

_IRQL_requires_max_(DISPATCH_LEVEL)
QUIC_STATUS
RawSocketSend(
    _In_ CXPLAT_SOCKET_RAW* Socket,
    _In_ const CXPLAT_ROUTE* Route,
    _In_ CXPLAT_SEND_DATA* SendData
    );

void
RawResolveRouteComplete(
    _In_ void* Context,
    _Inout_ CXPLAT_ROUTE* Route,
    _In_reads_bytes_(6) const uint8_t* PhysicalAddress,
    _In_ uint32_t PathId
    );

_IRQL_requires_max_(PASSIVE_LEVEL)
QUIC_STATUS
RawResolveRoute(
    _In_ CXPLAT_SOCKET_RAW* Sock,
    _Inout_ CXPLAT_ROUTE* Route,
    _In_ uint32_t PathId,
    _In_ void* Context,
    _In_ CXPLAT_ROUTE_RESOLUTION_CALLBACK_HANDLER Callback
    );

_IRQL_requires_max_(PASSIVE_LEVEL)
void
RawUpdateRoute(
    _Inout_ CXPLAT_ROUTE* DstRoute,
    _In_ CXPLAT_ROUTE* SrcRoute
    );

#endif

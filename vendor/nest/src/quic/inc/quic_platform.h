#pragma once

#include <stddef.h>

#if defined(__cplusplus)
extern "C" {
#endif

#define IS_POWER_OF_TWO(x) (((x) != 0) && (((x) & ((x) - 1)) == 0))

#define CXPLAT_MAX(a,b) (((a) > (b)) ? (a) : (b))

#define CXPLAT_MIN(a,b) (((a) < (b)) ? (a) : (b))




#define NS_TO_US(x)     ((x) / 1000)
#define US_TO_NS(x)     ((x) * 1000)
#define NS100_TO_US(x)  ((x) / 10)
#define US_TO_NS100(x)  ((x) * 10)
#define MS_TO_NS100(x)  ((x)*10000)
#define NS100_TO_MS(x)  ((x)/10000)
#define US_TO_MS(x)     ((x) / 1000)
#define US_TO_MS_CEIL(x) (((x) + 999) / 1000)
#define MS_TO_US(x)     ((x) * 1000)
#define US_TO_S(x)      ((x) / (1000 * 1000))
#define S_TO_US(x)      ((x) * 1000 * 1000)
#define S_TO_NS(x)      ((x) * 1000 * 1000 * 1000)
#define MS_TO_S(x)      ((x) / 1000)
#define S_TO_MS(x)      ((x) * 1000)

#define CXPLAT_CONTAINING_RECORD(address, type, field) \
    ((type *)((uint8_t*)(address) - offsetof(type, field)))

#define CXPLAT_FIELD_SIZE(type, field) (sizeof(((type *)0)->field))

#define CXPLAT_STRUCT_SIZE_THRU_FIELD(Type, Field) \
    (offsetof(Type, Field) + sizeof(((Type*)0)->Field))

#define CXPLAT_STRUCT_HAS_FIELD(Type, Size, Field) \
    (Size >= CXPLAT_STRUCT_SIZE_THRU_FIELD(Type, Field))

typedef struct CXPLAT_LIST_ENTRY {
    struct CXPLAT_LIST_ENTRY* Flink;
    struct CXPLAT_LIST_ENTRY* Blink;
} CXPLAT_LIST_ENTRY;

typedef struct CXPLAT_SLIST_ENTRY {
    struct CXPLAT_SLIST_ENTRY* Next;
} CXPLAT_SLIST_ENTRY;

#ifndef FORCEINLINE
#if (_MSC_VER >= 1200)
#define FORCEINLINE __forceinline
#else
#define FORCEINLINE QUIC_INLINE
#endif
#endif





#define QUIC_POOL_GENERIC                   'CIUQ'
#define QUIC_POOL_SILO                      '00cQ'
#define QUIC_POOL_CONN                      '10cQ'
#define QUIC_POOL_TP                        '20cQ'
#define QUIC_POOL_STREAM                    '30cQ'
#define QUIC_POOL_SBUF                      '40cQ'
#define QUIC_POOL_META                      '50cQ'
#define QUIC_POOL_DATA                      '60cQ'
#define QUIC_POOL_TEST                      '70cQ'
#define QUIC_POOL_PERF                      '80cQ'
#define QUIC_POOL_TOOL                      '90cQ'
#define QUIC_POOL_WORKER                    'A0cQ'
#define QUIC_POOL_LISTENER                  'B0cQ'
#define QUIC_POOL_CID                       'C0cQ'
#define QUIC_POOL_CIDHASH                   'D0cQ'
#define QUIC_POOL_CIDLIST                   'E0cQ'
#define QUIC_POOL__UNUSED_1_                'F0cQ'
#define QUIC_POOL_ALPN                      '01cQ'
#define QUIC_POOL_RANGE                     '11cQ'
#define QUIC_POOL_SENDBUF                   '21cQ'
#define QUIC_POOL_RECVBUF                   '31cQ'
#define QUIC_POOL_TIMERWHEEL                '41cQ'
#define QUIC_POOL_REGISTRATION              '51cQ'
#define QUIC_POOL_CONFIG                    '61cQ'
#define QUIC_POOL_BINDING                   '71cQ'
#define QUIC_POOL_API                       '81cQ'
#define QUIC_POOL_PERPROC                   '91cQ'
#define QUIC_POOL_PLATFORM_SENDCTX          'A1cQ'
#define QUIC_POOL_TLS_ACHCTX                'B1cQ'
#define QUIC_POOL_TLS_SNI                   'C1cQ'
#define QUIC_POOL_TLS_PRINCIPAL             'D1cQ'
#define QUIC_POOL_TLS_CTX                   'E1cQ'
#define QUIC_POOL_TLS_TRANSPARAMS           'F1cQ'
#define QUIC_POOL_CUSTOM_THREAD             '02cQ'
#define QUIC_POOL_TLS_SECCONF               '12cQ'
#define QUIC_POOL_TLS_PACKETKEY             '22cQ'
#define QUIC_POOL_TLS_KEY                   '32cQ'
#define QUIC_POOL_TLS_HP_KEY                '42cQ'
#define QUIC_POOL_TLS_HASH                  '52cQ'
#define QUIC_POOL_TLS_EXTRAS                '62cQ'
#define QUIC_POOL_TMP_ALLOC                 '72cQ'
#define QUIC_POOL_PLATFORM_TMP_ALLOC        '82cQ'
#define QUIC_POOL_PLATFORM_PROC             '92cQ'
#define QUIC_POOL_PLATFORM_GENERIC          'A2cQ'
#define QUIC_POOL_DATAPATH                  'B2cQ'
#define QUIC_POOL_SOCKET                    'C2cQ'
#define QUIC_POOL_STORAGE                   'D2cQ'
#define QUIC_POOL_HASHTABLE                 'E2cQ'
#define QUIC_POOL_HASHTABLE_MEMBER          'F2cQ'
#define QUIC_POOL_LOOKUP_HASHTABLE          '03cQ'
#define QUIC_POOL_REMOTE_HASH               '13cQ'
#define QUIC_POOL_SERVERNAME                '23cQ'
#define QUIC_POOL_APP_RESUMPTION_DATA       '33cQ'
#define QUIC_POOL_INITIAL_TOKEN             '43cQ'
#define QUIC_POOL_CLOSE_REASON              '53cQ'
#define QUIC_POOL_SERVER_CRYPTO_TICKET      '63cQ'
#define QUIC_POOL_CLIENT_CRYPTO_TICKET      '73cQ'
#define QUIC_POOL_CRYPTO_RESUMPTION_TICKET  '83cQ'
#define QUIC_POOL_TLS_BUFFER                '93cQ'
#define QUIC_POOL_SEND_REQUEST              'A3cQ'
#define QUIC_POOL_API_CTX                   'B3cQ'
#define QUIC_POOL_STATELESS_CTX             'C3cQ'
#define QUIC_POOL_OPER                      'D3cQ'
#define QUIC_POOL_EVENT                     'E3cQ'
#define QUIC_POOL_TLS_PFX                   'F3cQ'
#define QUIC_POOL_VERSION_SETTINGS          '04cQ'
#define QUIC_POOL_DEFAULT_COMPAT_VER_LIST   '14cQ'
#define QUIC_POOL_VERSION_INFO              '24cQ'
#define QUIC_POOL_PROCESS                   '34cQ'
#define QUIC_POOL_TLS_TMP_TP                '44cQ'
#define QUIC_POOL_PCP                       '54cQ'
#define QUIC_POOL_DATAPATH_ADDRESSES        '64cQ'
#define QUIC_POOL_TLS_TICKET_KEY            '74cQ'
#define QUIC_POOL_TLS_CIPHER_SUITE_STRING   '84cQ'
#define QUIC_POOL_PLATFORM_WORKER           '94cQ'
#define QUIC_POOL_ROUTE_RESOLUTION_WORKER   'A4cQ'
#define QUIC_POOL_ROUTE_RESOLUTION_OPER     'B4cQ'
#define QUIC_POOL_EXECUTION_CONFIG          'C4cQ'
#define QUIC_POOL_APP_BUFFER_CHUNK          'D4cQ'
#define QUIC_POOL_CONN_POOL_API_TABLE       'E4cQ'
#define QUIC_POOL_DATAPATH_RSS_CONFIG       'F4cQ'
#define QUIC_POOL_TLS_AUX_DATA              '05cQ'
#define QUIC_POOL_XDP_MAP_CONFIG            '25cQ'

typedef enum CXPLAT_THREAD_FLAGS {
    CXPLAT_THREAD_FLAG_NONE               = 0x0000,
    CXPLAT_THREAD_FLAG_SET_IDEAL_PROC     = 0x0001,
    CXPLAT_THREAD_FLAG_SET_AFFINITIZE     = 0x0002,
    CXPLAT_THREAD_FLAG_HIGH_PRIORITY      = 0x0004
} CXPLAT_THREAD_FLAGS;

#ifdef DEFINE_ENUM_FLAG_OPERATORS
DEFINE_ENUM_FLAG_OPERATORS(CXPLAT_THREAD_FLAGS);
#endif

#ifdef _KERNEL_MODE
#define CX_PLATFORM_TYPE 1
#include "quic_platform_winkernel.h"
#elif _WIN32
#define CX_PLATFORM_TYPE 2
#include "quic_platform_winuser.h"
#elif CX_PLATFORM_LINUX
#define CX_PLATFORM_TYPE 3
#define CX_PLATFORM_USES_TLS_BUILTIN_CERTIFICATE 1
#include "quic_platform_posix.h"
#elif CX_PLATFORM_DARWIN
#define CX_PLATFORM_TYPE 4
#include "quic_platform_posix.h"
#else
#define CX_PLATFORM_TYPE 0xFF
#error "Unsupported Platform"
#endif

#if defined(__cplusplus)
extern "C" {
#endif








QUIC_INLINE
uint64_t
CxPlatEwma(
    _In_ uint64_t Average,
    _In_ uint64_t Sample,
    _In_ uint64_t Weight
    )
{
    CXPLAT_DBG_ASSERT(Weight > 0);
    return ((Weight - 1) * Average + Sample) / Weight;
}








PAGEDX
_IRQL_requires_max_(PASSIVE_LEVEL)
void
CxPlatSystemLoad(
    void
    );




PAGEDX
_IRQL_requires_max_(PASSIVE_LEVEL)
void
CxPlatSystemUnload(
    void
    );





PAGEDX
_IRQL_requires_max_(PASSIVE_LEVEL)
QUIC_STATUS
CxPlatInitialize(
    void
    );





PAGEDX
_IRQL_requires_max_(PASSIVE_LEVEL)
void
CxPlatUninitialize(
    void
    );

#if defined(__cplusplus)
}
#endif





#define QuicListEntryValidate(Entry) \
    CXPLAT_DBG_ASSERT( \
        (((Entry->Flink)->Blink) == Entry) && \
        (((Entry->Blink)->Flink) == Entry))

FORCEINLINE
void
CxPlatListInitializeHead(
    _Out_ CXPLAT_LIST_ENTRY* ListHead
    )
{
    ListHead->Flink = ListHead->Blink = ListHead;
}

_Must_inspect_result_
FORCEINLINE
BOOLEAN
CxPlatListIsEmpty(
    _In_ const CXPLAT_LIST_ENTRY* ListHead
    )
{
    CXPLAT_DBG_ASSERT(ListHead->Flink != NULL);
    return (BOOLEAN)(ListHead->Flink == ListHead);
}

_Must_inspect_result_
FORCEINLINE
BOOLEAN
CxPlatListIsEmptyNoFence(
    _In_ const CXPLAT_LIST_ENTRY* ListHead
    )
{
    return (BOOLEAN)(QuicReadPtrNoFence((void**)&ListHead->Flink) == ListHead);
}

FORCEINLINE
void
CxPlatListInsertHead(
    _Inout_ CXPLAT_LIST_ENTRY* ListHead,
    _Out_ __drv_aliasesMem CXPLAT_LIST_ENTRY* Entry
    )
{
    QuicListEntryValidate(ListHead);
    CXPLAT_LIST_ENTRY* Flink = ListHead->Flink;
    Entry->Flink = Flink;
    Entry->Blink = ListHead;
    Flink->Blink = Entry;
    ListHead->Flink = Entry;
}

FORCEINLINE
void
CxPlatListInsertTail(
    _Inout_ CXPLAT_LIST_ENTRY* ListHead,
    _Inout_ __drv_aliasesMem CXPLAT_LIST_ENTRY* Entry
    )
{
    QuicListEntryValidate(ListHead);
    CXPLAT_LIST_ENTRY* Blink = ListHead->Blink;
    Entry->Flink = ListHead;
    Entry->Blink = Blink;
    Blink->Flink = Entry;
    ListHead->Blink = Entry;
}

FORCEINLINE
void
CxPlatListInsertAfter(
    _Inout_ CXPLAT_LIST_ENTRY* ListEntry,
    _Inout_ __drv_aliasesMem CXPLAT_LIST_ENTRY* NewEntry
    )
{
    QuicListEntryValidate(ListEntry);
    CXPLAT_LIST_ENTRY* Flink = ListEntry->Flink;
    ListEntry->Flink = NewEntry;
    NewEntry->Flink = Flink;
    NewEntry->Blink = ListEntry;
    Flink->Blink = NewEntry;
}

FORCEINLINE
CXPLAT_LIST_ENTRY*
CxPlatListRemoveHead(
    _Inout_ CXPLAT_LIST_ENTRY* ListHead
    )
{
    QuicListEntryValidate(ListHead);
    CXPLAT_LIST_ENTRY* Entry = ListHead->Flink;
    CXPLAT_LIST_ENTRY* Flink = Entry->Flink;
    ListHead->Flink = Flink;
    Flink->Blink = ListHead;
    return Entry;
}

FORCEINLINE
BOOLEAN
CxPlatListEntryRemove(
    _In_ CXPLAT_LIST_ENTRY* Entry
    )
{
    QuicListEntryValidate(Entry);
    CXPLAT_LIST_ENTRY* Flink = Entry->Flink;
    CXPLAT_LIST_ENTRY* Blink = Entry->Blink;
    Blink->Flink = Flink;
    Flink->Blink = Blink;
    return (BOOLEAN)(Flink == Blink);
}

QUIC_INLINE
void
CxPlatListMoveItems(
    _Inout_ CXPLAT_LIST_ENTRY* Source,
    _Inout_ CXPLAT_LIST_ENTRY* Destination
    )
{



    if (!CxPlatListIsEmpty(Source)) {

        if (CxPlatListIsEmpty(Destination)) {




            Destination->Flink = Source->Flink;
            Destination->Blink = Source->Blink;




            Destination->Flink->Blink = Destination;
            Destination->Blink->Flink = Destination;

        } else {





            Source->Flink->Blink = Destination->Blink;
            Destination->Blink->Flink = Source->Flink;




            Source->Blink->Flink = Destination;
            Destination->Blink = Source->Blink;
        }




        CxPlatListInitializeHead(Source);
    }
}

FORCEINLINE
void
CxPlatListPushEntry(
    _Inout_ CXPLAT_SLIST_ENTRY* ListHead,
    _Inout_ __drv_aliasesMem CXPLAT_SLIST_ENTRY* Entry
    )
{
    Entry->Next = ListHead->Next;
    ListHead->Next = Entry;
}

FORCEINLINE
CXPLAT_SLIST_ENTRY*
CxPlatListPopEntry(
    _Inout_ CXPLAT_SLIST_ENTRY* ListHead
    )
{
    CXPLAT_SLIST_ENTRY* FirstEntry = ListHead->Next;
    if (FirstEntry != NULL) {
        ListHead->Next = FirstEntry->Next;
    }
    return FirstEntry;
}

#include "quic_hashtable.h"
#include "quic_toeplitz.h"

#ifdef DEBUG
void
CxPlatSetAllocFailDenominator(
    _In_ int32_t Value
    );

int32_t
CxPlatGetAllocFailDenominator(
    );
#endif

#ifdef DEBUG
#define CxPlatIsRandomMemoryFailureEnabled() (CxPlatGetAllocFailDenominator() != 0)
#else
#define CxPlatIsRandomMemoryFailureEnabled() (FALSE)
#endif






typedef struct QUIC_EXECUTION QUIC_EXECUTION;
typedef struct QUIC_GLOBAL_EXECUTION_CONFIG QUIC_GLOBAL_EXECUTION_CONFIG;
typedef struct QUIC_EXECUTION_CONFIG QUIC_EXECUTION_CONFIG;
typedef struct CXPLAT_EXECUTION_CONTEXT CXPLAT_EXECUTION_CONTEXT;

typedef struct CXPLAT_EXECUTION_STATE {
    uint64_t TimeNow;
    uint64_t LastWorkTime;
    uint64_t LastPoolProcessTime;
    uint32_t WaitTime;
    uint32_t NoWorkCount;
    CXPLAT_THREAD_ID ThreadID;
} CXPLAT_EXECUTION_STATE;

typedef struct CXPLAT_WORKER_POOL CXPLAT_WORKER_POOL;

#ifndef _KERNEL_MODE








typedef enum CXPLAT_WORKER_POOL_REF {

    CXPLAT_WORKER_POOL_REF_EXTERNAL,
    CXPLAT_WORKER_POOL_REF_LIBRARY,
    CXPLAT_WORKER_POOL_REF_EPOLL,
    CXPLAT_WORKER_POOL_REF_IOURING,
    CXPLAT_WORKER_POOL_REF_KQUEUE,
    CXPLAT_WORKER_POOL_REF_RAW,
    CXPLAT_WORKER_POOL_REF_WINSOCK,
    CXPLAT_WORKER_POOL_REF_TOOL,

    CXPLAT_WORKER_POOL_REF_COUNT

} CXPLAT_WORKER_POOL_REF;

CXPLAT_WORKER_POOL*
CxPlatWorkerPoolCreate(
    _In_opt_ QUIC_GLOBAL_EXECUTION_CONFIG* Config,
    _In_ CXPLAT_WORKER_POOL_REF RefType
    );

_Success_(return != NULL)
CXPLAT_WORKER_POOL*
CxPlatWorkerPoolCreateExternal(
    _In_ uint32_t Count,
    _In_reads_(Count) QUIC_EXECUTION_CONFIG* Configs,
    _Out_writes_(Count) QUIC_EXECUTION** Executions
    );

void
CxPlatWorkerPoolDelete(
    _In_opt_ CXPLAT_WORKER_POOL* WorkerPool,
    _In_ CXPLAT_WORKER_POOL_REF RefType
    );

uint32_t
CxPlatWorkerPoolGetCount(
    _In_ CXPLAT_WORKER_POOL* WorkerPool
    );

BOOLEAN
CxPlatWorkerPoolAddRef(
    _In_ CXPLAT_WORKER_POOL* WorkerPool,
    _In_ CXPLAT_WORKER_POOL_REF RefType
    );

void
CxPlatWorkerPoolRelease(
    _In_ CXPLAT_WORKER_POOL* WorkerPool,
    _In_ CXPLAT_WORKER_POOL_REF RefType
    );

uint32_t
CxPlatWorkerPoolGetIdealProcessor(
    _In_ CXPLAT_WORKER_POOL* WorkerPool,
    _In_ uint32_t Index
    );

CXPLAT_EVENTQ*
CxPlatWorkerPoolGetEventQ(
    _In_ CXPLAT_WORKER_POOL* WorkerPool,
    _In_ uint16_t Index
    );

void
CxPlatWorkerPoolAddExecutionContext(
    _In_ CXPLAT_WORKER_POOL* WorkerPool,
    _Inout_ CXPLAT_EXECUTION_CONTEXT* Context,
    _In_ uint16_t Index
    );

uint32_t
CxPlatWorkerPoolWorkerPoll(
    _In_ QUIC_EXECUTION* Execution
    );





typedef struct CXPLAT_POOL_EX {
    CXPLAT_POOL Base;
    CXPLAT_LIST_ENTRY Link;
    void* Owner;
} CXPLAT_POOL_EX;

void
CxPlatAddDynamicPoolAllocator(
    _In_ CXPLAT_WORKER_POOL* WorkerPool,
    _Inout_ CXPLAT_POOL_EX* Pool,
    _In_ uint16_t Index
    );

void
CxPlatRemoveDynamicPoolAllocator(
    _Inout_ CXPLAT_POOL_EX* Pool
    );

#endif




typedef
_IRQL_requires_max_(PASSIVE_LEVEL)
BOOLEAN
(*CXPLAT_EXECUTION_FN)(
    _Inout_ void* Context,
    _Inout_ CXPLAT_EXECUTION_STATE* State
    );

typedef struct CXPLAT_EXECUTION_CONTEXT {

    CXPLAT_SLIST_ENTRY Entry;
    void* Context;
    void* CxPlatContext;
    CXPLAT_EXECUTION_FN Callback;
    uint64_t NextTimeUs;
    volatile BOOLEAN Ready;

} CXPLAT_EXECUTION_CONTEXT;

#ifdef _KERNEL_MODE
#define CxPlatWakeExecutionContext(Context) CXPLAT_FRE_ASSERT(FALSE)
#if DEBUG
#define CxPlatWorkerIsThisThread(Context) TRUE
#else
#define CxPlatWorkerIsThisThread(Context) CXPLAT_FRE_ASSERT(FALSE)
#endif
#else
void
CxPlatWakeExecutionContext(
    _In_ CXPLAT_EXECUTION_CONTEXT* Context
    );

BOOLEAN
CxPlatWorkerIsThisThread(
    _In_ CXPLAT_EXECUTION_CONTEXT* Context
    );
#endif





#ifdef QUIC_TEST_APIS

#if defined(__cplusplus)
extern "C" {
#endif

typedef struct QUIC_CREDENTIAL_CONFIG QUIC_CREDENTIAL_CONFIG;
typedef struct QUIC_CERTIFICATE_HASH QUIC_CERTIFICATE_HASH;
typedef struct QUIC_CERTIFICATE_HASH_STORE QUIC_CERTIFICATE_HASH_STORE;
typedef struct QUIC_CERTIFICATE_FILE QUIC_CERTIFICATE_FILE;
typedef struct QUIC_CERTIFICATE_FILE_PROTECTED QUIC_CERTIFICATE_FILE_PROTECTED;
typedef struct QUIC_CERTIFICATE_PKCS12 QUIC_CERTIFICATE_PKCS12;

typedef enum CXPLAT_SELF_SIGN_CERT_TYPE {
    CXPLAT_SELF_SIGN_CERT_USER,
    CXPLAT_SELF_SIGN_CERT_MACHINE,
    CXPLAT_SELF_SIGN_CA_CERT_USER,
    CXPLAT_SELF_SIGN_CA_CERT_MACHINE
} CXPLAT_SELF_SIGN_CERT_TYPE;

typedef enum CXPLAT_TEST_CERT_TYPE {
    CXPLAT_TEST_CERT_VALID_SERVER,
    CXPLAT_TEST_CERT_VALID_CLIENT,
    CXPLAT_TEST_CERT_EXPIRED_SERVER,
    CXPLAT_TEST_CERT_EXPIRED_CLIENT,
    CXPLAT_TEST_CERT_SELF_SIGNED_SERVER,
    CXPLAT_TEST_CERT_SELF_SIGNED_CLIENT,
    CXPLAT_TEST_CERT_CA_SERVER,
    CXPLAT_TEST_CERT_CA_CLIENT,
} CXPLAT_TEST_CERT_TYPE;

_IRQL_requires_max_(PASSIVE_LEVEL)
const char*
CxPlatGetSelfSignedCertCaCertificateFileName(
    _In_ BOOLEAN ClientCertificate
    );


_IRQL_requires_max_(PASSIVE_LEVEL)
QUIC_CREDENTIAL_CONFIG*
CxPlatGetSelfSignedCert(
    _In_ CXPLAT_SELF_SIGN_CERT_TYPE Type,
    _In_ BOOLEAN ClientCertificate,
    _In_z_ const char* CaCertificateFile
    );

_IRQL_requires_max_(PASSIVE_LEVEL)
_Success_(return == TRUE)
BOOLEAN
CxPlatGetTestCertificate(
    _In_ CXPLAT_TEST_CERT_TYPE Type,
    _In_ CXPLAT_SELF_SIGN_CERT_TYPE StoreType,
    _In_ uint32_t CredType,
    _Out_ QUIC_CREDENTIAL_CONFIG* Params,
    _When_(CredType == QUIC_CREDENTIAL_TYPE_CERTIFICATE_HASH, _Out_)
    _When_(CredType != QUIC_CREDENTIAL_TYPE_CERTIFICATE_HASH, _Reserved_)
        QUIC_CERTIFICATE_HASH* CertHash,
    _When_(CredType == QUIC_CREDENTIAL_TYPE_CERTIFICATE_HASH_STORE, _Out_)
    _When_(CredType != QUIC_CREDENTIAL_TYPE_CERTIFICATE_HASH_STORE, _Reserved_)
        QUIC_CERTIFICATE_HASH_STORE* CertHashStore,
    _When_(CredType == QUIC_CREDENTIAL_TYPE_CERTIFICATE_FILE, _Out_)
    _When_(CredType != QUIC_CREDENTIAL_TYPE_CERTIFICATE_FILE, _Reserved_)
        QUIC_CERTIFICATE_FILE* CertFile,
    _When_(CredType == QUIC_CREDENTIAL_TYPE_CERTIFICATE_FILE_PROTECTED, _Out_)
    _When_(CredType != QUIC_CREDENTIAL_TYPE_CERTIFICATE_FILE_PROTECTED, _Reserved_)
        QUIC_CERTIFICATE_FILE_PROTECTED* CertFileProtected,
    _When_(CredType == QUIC_CREDENTIAL_TYPE_CERTIFICATE_PKCS12, _Out_)
    _When_(CredType != QUIC_CREDENTIAL_TYPE_CERTIFICATE_PKCS12, _Reserved_)
        QUIC_CERTIFICATE_PKCS12* Pkcs12,
    _When_(CredType == QUIC_CREDENTIAL_TYPE_NONE, _Out_z_bytecap_(100))
    _When_(CredType != QUIC_CREDENTIAL_TYPE_NONE, _Reserved_)
        char Principal[100]
    );

_IRQL_requires_max_(PASSIVE_LEVEL)
void
CxPlatFreeSelfSignedCert(
    _In_ const QUIC_CREDENTIAL_CONFIG* CredConfig
    );

_IRQL_requires_max_(PASSIVE_LEVEL)
void
CxPlatFreeSelfSignedCertCaFile(
    _In_z_ const char* CaFile
    );

_IRQL_requires_max_(PASSIVE_LEVEL)
void
CxPlatFreeTestCert(
    _In_ QUIC_CREDENTIAL_CONFIG* Params
    );

#if defined(__cplusplus)
}
#endif

#endif

#if defined(__cplusplus)
}
#endif

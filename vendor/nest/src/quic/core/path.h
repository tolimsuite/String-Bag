#if defined(__cplusplus)
extern "C" {
#endif




























typedef enum ECN_VALIDATION_STATE {
    ECN_VALIDATION_TESTING,
    ECN_VALIDATION_UNKNOWN,
    ECN_VALIDATION_CAPABLE,
    ECN_VALIDATION_FAILED,
} ECN_VALIDATION_STATE;




typedef struct QUIC_PATH {




    uint32_t ID;




    BOOLEAN InUse : 1;




    BOOLEAN IsActive : 1;





    BOOLEAN InitiatedCidUpdate : 1;





    BOOLEAN GotFirstRttSample : 1;




    BOOLEAN GotValidPacket : 1;




    BOOLEAN IsPeerValidated : 1;




    BOOLEAN IsMinMtuValidated : 1;




    BOOLEAN SpinBit : 1;




    BOOLEAN SendChallenge : 1;




    BOOLEAN SendResponse : 1;




    uint8_t PartitionUpdated : 1;




    uint8_t EcnValidationState : 2;




    BOOLEAN EncryptionOffloading : 1;




    uint64_t EcnTestingEndingTime;




    uint16_t Mtu;




    uint16_t LocalMtu;




    QUIC_MTU_DISCOVERY MtuDiscovery;




    QUIC_BINDING* Binding;




    CXPLAT_ROUTE Route;




    QUIC_CID_LIST_ENTRY* DestCid;




    uint64_t SmoothedRtt;
    uint64_t LatestRttSample;
    uint64_t MinRtt;
    uint64_t MaxRtt;
    uint64_t RttVariance;
    uint64_t OneWayDelay;
    uint64_t OneWayDelayLatest;






    uint32_t Allowance;





    uint8_t Response[8];




    uint8_t Challenge[8];




    uint64_t PathValidationStartTime;

} QUIC_PATH;

#if DEBUG
QUIC_INLINE
void
QuicPathValidate(
    _In_ const QUIC_PATH* Path
    );
#endif

CXPLAT_STATIC_ASSERT(
    sizeof(QUIC_PATH) < 256,
    "Ensure path struct stays small since we prealloc them");

typedef struct QUIC_PATH_SET {




    _Field_size_(Count)
    QUIC_PATH Paths[QUIC_MAX_PATH_COUNT];




    _Field_range_(0, QUIC_MAX_PATH_COUNT)
    uint8_t Count;




    uint32_t NextPathId;





    uint32_t PendingActivePathId;

} QUIC_PATH_SET;

_IRQL_requires_max_(PASSIVE_LEVEL)
void
QuicPathSetInitialize(
    _Out_ QUIC_PATH_SET* PathSet,
    _In_ QUIC_CONNECTION* Connection
    );





_IRQL_requires_max_(PASSIVE_LEVEL)
QUIC_PATH*
QuicPathGetActive(
    _In_ const QUIC_PATH_SET* PathSet
    );





_IRQL_requires_max_(PASSIVE_LEVEL)
void
QuicPathUpdateActive(
    _In_ QUIC_CONNECTION* Connection
    );







_IRQL_requires_max_(PASSIVE_LEVEL)
BOOLEAN
QuicPathRemove(
    _In_ QUIC_CONNECTION* Connection,
    _In_ QUIC_PATH* Path
    );

_IRQL_requires_max_(PASSIVE_LEVEL)
void
QuicPathUpdateDestCids(
    _In_ QUIC_PATH_SET* PathSet,
    _In_ QUIC_CONNECTION* Connection
    );

_IRQL_requires_max_(PASSIVE_LEVEL)
void
QuicPathSetAllowance(
    _In_ QUIC_CONNECTION* Connection,
    _In_ QUIC_PATH* Path,
    _In_ uint32_t NewAllowance
    );

_IRQL_requires_max_(PASSIVE_LEVEL)
QUIC_INLINE
void
QuicPathIncrementAllowance(
    _In_ QUIC_CONNECTION* Connection,
    _In_ QUIC_PATH* Path,
    _In_ uint32_t Amount
    )
{
    QuicPathSetAllowance(Connection, Path, Path->Allowance + Amount);
}

_IRQL_requires_max_(PASSIVE_LEVEL)
QUIC_INLINE
void
QuicPathDecrementAllowance(
    _In_ QUIC_CONNECTION* Connection,
    _In_ QUIC_PATH* Path,
    _In_ uint32_t Amount
    )
{
    QuicPathSetAllowance(
        Connection,
        Path,
        Path->Allowance <= Amount ? 0 : (Path->Allowance - Amount));
}




QUIC_INLINE
uint16_t
QuicPathGetDatagramPayloadSize(
    _In_ const QUIC_PATH* Path
    )
{
    return
        MaxUdpPayloadSizeForFamily(
            QuicAddrGetFamily(&Path->Route.RemoteAddress), Path->Mtu);
}

typedef enum QUIC_PATH_VALID_REASON {
    QUIC_PATH_VALID_INITIAL_TOKEN,
    QUIC_PATH_VALID_HANDSHAKE_PACKET,
    QUIC_PATH_VALID_PATH_RESPONSE
} QUIC_PATH_VALID_REASON;

_IRQL_requires_max_(PASSIVE_LEVEL)
void
QuicPathSetValid(
    _In_ QUIC_CONNECTION* Connection,
    _In_ QUIC_PATH* Path,
    _In_ QUIC_PATH_VALID_REASON Reason
    );

_IRQL_requires_max_(PASSIVE_LEVEL)
_Ret_maybenull_
_Success_(return != NULL)
QUIC_PATH*
QuicConnGetPathByID(
    _In_ QUIC_CONNECTION* Connection,
    _In_ uint32_t ID
    );

_IRQL_requires_max_(PASSIVE_LEVEL)
BOOLEAN
QuicPathMatchPacket(
    _In_ const QUIC_PATH* Path,
    _In_ const QUIC_RX_PACKET* Packet
    );

_IRQL_requires_max_(PASSIVE_LEVEL)
_Ret_maybenull_
QUIC_PATH*
QuicConnGetPathForPacket(
    _In_ QUIC_CONNECTION* Connection,
    _In_ const QUIC_RX_PACKET* Packet
    );

_IRQL_requires_max_(PASSIVE_LEVEL)
void
QuicCopyRouteInfo(
    _Inout_ CXPLAT_ROUTE* DstRoute,
    _In_ CXPLAT_ROUTE* SrcRoute
    );




_IRQL_requires_max_(PASSIVE_LEVEL)
void
QuicPathUpdateQeo(
    _In_ QUIC_CONNECTION* Connection,
    _In_ QUIC_PATH* Path,
    _In_ CXPLAT_QEO_OPERATION Operation
    );

#if defined(__cplusplus)
}
#endif

#if defined(__cplusplus)
extern "C" {
#endif

typedef struct QUIC_RETRY_KEY {
    CXPLAT_KEY* Key;
    int64_t Index;
} QUIC_RETRY_KEY;

typedef struct QUIC_CACHEALIGN QUIC_PARTITION {




    uint16_t Index;




    uint16_t Processor;




    uint64_t SendBatchId;
    uint64_t SendPacketId;
    uint64_t ReceivePacketId;




    CXPLAT_HASH* ResetTokenHash;
    CXPLAT_LOCK ResetTokenLock;




    CXPLAT_DISPATCH_LOCK StatelessRetryKeysLock;
    QUIC_RETRY_KEY StatelessRetryKeys[2];




    CXPLAT_POOL ConnectionPool;
    CXPLAT_POOL TransportParamPool;
    CXPLAT_POOL PacketSpacePool;
    CXPLAT_POOL StreamPool;
    CXPLAT_POOL DefaultReceiveBufferPool;
    CXPLAT_POOL SendRequestPool;
    QUIC_SENT_PACKET_POOL SentPacketPool;
    CXPLAT_POOL ApiContextPool;
    CXPLAT_POOL StatelessContextPool;
    CXPLAT_POOL OperPool;
    CXPLAT_POOL AppBufferChunkPool;




    int64_t PerfCounters[QUIC_PERF_COUNTER_MAX];

} QUIC_PARTITION;




QUIC_STATUS
QuicPartitionInitialize(
    _Inout_ QUIC_PARTITION* Partition,
    _In_ uint16_t Index,
    _In_ uint16_t Processor,
    _In_ CXPLAT_HASH_TYPE HashType,
    _In_reads_(ResetHashKeyLength)
        const uint8_t* const ResetHashKey,
    _In_ uint32_t ResetHashKeyLength
    );

void
QuicPartitionUninitialize(
    _Inout_ QUIC_PARTITION* Partition
    );




_IRQL_requires_max_(DISPATCH_LEVEL)
_Requires_lock_held_(Partition->StatelessRetryKeysLock)
_Ret_maybenull_
CXPLAT_KEY*
QuicPartitionGetCurrentStatelessRetryKey(
    _In_ QUIC_PARTITION* Partition
    );




_IRQL_requires_max_(DISPATCH_LEVEL)
_Requires_lock_held_(Partition->StatelessRetryKeysLock)
_Ret_maybenull_
CXPLAT_KEY*
QuicPartitionGetStatelessRetryKeyForTimestamp(
    _In_ QUIC_PARTITION* Partition,
    _In_ int64_t Timestamp
    );

_IRQL_requires_max_(PASSIVE_LEVEL)
QUIC_INLINE
QUIC_STATUS
QuicPartitionUpdateStatelessResetKey(
    _Inout_ QUIC_PARTITION* Partition,
    _In_ CXPLAT_HASH_TYPE HashType,
    _In_reads_(ResetHashKeyLength)
        const uint8_t* const ResetHashKey,
    _In_ uint32_t ResetHashKeyLength
    )
{
    CXPLAT_HASH* NewResetTokenHash = NULL;
    QUIC_STATUS Status =
        CxPlatHashCreate(
            HashType,
            ResetHashKey,
            ResetHashKeyLength,
            &NewResetTokenHash);
    if (QUIC_FAILED(Status)) {
        return Status;
    }

    CxPlatLockAcquire(&Partition->ResetTokenLock);
    CxPlatHashFree(Partition->ResetTokenHash);
    Partition->ResetTokenHash = NewResetTokenHash;
    CxPlatLockRelease(&Partition->ResetTokenLock);

    return QUIC_STATUS_SUCCESS;
}

_IRQL_requires_max_(DISPATCH_LEVEL)
QUIC_INLINE
void
QuicPerfCounterAdd(
    _In_ QUIC_PARTITION* Partition,
    _In_ QUIC_PERFORMANCE_COUNTERS Type,
    _In_ int64_t Value
    )
{
    CXPLAT_DBG_ASSERT(Type >= 0 && Type < QUIC_PERF_COUNTER_MAX);
    InterlockedExchangeAdd64(&Partition->PerfCounters[Type], Value);
}

#define QuicPerfCounterIncrement(Partition, Type) QuicPerfCounterAdd(Partition, Type, 1)
#define QuicPerfCounterDecrement(Partition, Type) QuicPerfCounterAdd(Partition, Type, -1)

#if defined(__cplusplus)
}
#endif

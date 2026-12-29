#include "precomp.h"
#ifdef QUIC_CLOG
#include "send_buffer.c.clog.h"
#endif

_IRQL_requires_max_(DISPATCH_LEVEL)
void
QuicSendBufferInitialize(
    _Inout_ QUIC_SEND_BUFFER* SendBuffer
    )
{
    SendBuffer->IdealBytes = QUIC_DEFAULT_IDEAL_SEND_BUFFER_SIZE;
}

_IRQL_requires_max_(DISPATCH_LEVEL)
void
QuicSendBufferUninitialize(
    _In_ QUIC_SEND_BUFFER* SendBuffer
    )
{
    UNREFERENCED_PARAMETER(SendBuffer);
}

_IRQL_requires_max_(DISPATCH_LEVEL)
_Success_(return != NULL)
uint8_t*
QuicSendBufferAlloc(
    _Inout_ QUIC_SEND_BUFFER* SendBuffer,
    _In_ uint32_t Size
    )
{
    uint8_t* Buf = (uint8_t*)CXPLAT_ALLOC_NONPAGED(Size, QUIC_POOL_SENDBUF);

    if (Buf != NULL) {
        SendBuffer->BufferedBytes += Size;
    } else {
        QuicTraceEvent(
            AllocFailure,
            "Allocation of '%s' failed. (%llu bytes)",
            "sendbuffer",
            Size);
    }

    return Buf;
}

_IRQL_requires_max_(DISPATCH_LEVEL)
void
QuicSendBufferFree(
    _Inout_ QUIC_SEND_BUFFER* SendBuffer,
    _In_ uint8_t* Buf,
    _In_ uint32_t Size
    )
{
    CXPLAT_FREE(Buf, QUIC_POOL_SENDBUF);
    SendBuffer->BufferedBytes -= Size;
}

_IRQL_requires_max_(DISPATCH_LEVEL)
BOOLEAN
QuicSendBufferHasSpace(
    _Inout_ QUIC_SEND_BUFFER* SendBuffer
    )
{
    return SendBuffer->BufferedBytes < SendBuffer->IdealBytes;
}

_IRQL_requires_max_(PASSIVE_LEVEL)
void
QuicSendBufferFill(
    _In_ QUIC_CONNECTION* Connection
    )
{
















    QUIC_SEND_REQUEST* Req;
    CXPLAT_LIST_ENTRY* Entry;

    CXPLAT_DBG_ASSERT(Connection->Settings.SendBufferingEnabled);

    Entry = Connection->Send.SendStreams.Flink;
    while (QuicSendBufferHasSpace(&Connection->SendBuffer) && Entry != &(Connection->Send.SendStreams)) {

        QUIC_STREAM* Stream = CXPLAT_CONTAINING_RECORD(Entry, QUIC_STREAM, SendLink);
        Entry = Entry->Flink;

#if DEBUG






        Req = Stream->SendRequests;
        while (Req != NULL && !!(Req->Flags & QUIC_SEND_FLAG_BUFFERED)) {
            Req = Req->Next;
        }
        CXPLAT_DBG_ASSERT(Req == Stream->SendBufferBookmark);
        while (Req != NULL) {
            CXPLAT_DBG_ASSERT(!(Req->Flags & QUIC_SEND_FLAG_BUFFERED));
            Req = Req->Next;
        }
#endif

        Req = Stream->SendBufferBookmark;




        while (Req != NULL && QuicSendBufferHasSpace(&Connection->SendBuffer)) {
            if (QUIC_FAILED(QuicStreamSendBufferRequest(Stream, Req))) {
                return;
            }
            Req = Req->Next;
        }

    }
}

_IRQL_requires_max_(DISPATCH_LEVEL)
uint32_t
QuicGetNextIdealBytes(
    _In_ uint32_t BaseValue
    )
{
    uint32_t Threshold = QUIC_DEFAULT_IDEAL_SEND_BUFFER_SIZE;





    while (Threshold <= BaseValue) {
        uint32_t NextThreshold = Threshold + (Threshold / 2);
        if (NextThreshold > QUIC_MAX_IDEAL_SEND_BUFFER_SIZE) {
            Threshold = QUIC_MAX_IDEAL_SEND_BUFFER_SIZE;
            break;
        }
        Threshold = NextThreshold;
    }

    return Threshold;
}

_IRQL_requires_max_(PASSIVE_LEVEL)
void
QuicSendBufferStreamAdjust(
    _In_ QUIC_STREAM* Stream
    )
{





    uint64_t ByteCount = Stream->Connection->SendBuffer.IdealBytes;
    if ((uint64_t)Stream->SendWindow < ByteCount) {
        const uint64_t SendWindowIdealBytes =
            QuicGetNextIdealBytes(Stream->SendWindow);
        if (SendWindowIdealBytes < ByteCount) {
            ByteCount = SendWindowIdealBytes;
        }
    }

    if (Stream->LastIdealSendBuffer != ByteCount) {
        Stream->LastIdealSendBuffer = ByteCount;

        QUIC_STREAM_EVENT Event;
        Event.Type = QUIC_STREAM_EVENT_IDEAL_SEND_BUFFER_SIZE;
        Event.IDEAL_SEND_BUFFER_SIZE.ByteCount = ByteCount;
        QuicTraceLogStreamVerbose(
            IndicateIdealSendBuffer,
            Stream,
            "Indicating QUIC_STREAM_EVENT_IDEAL_SEND_BUFFER_SIZE = %llu",
            Event.IDEAL_SEND_BUFFER_SIZE.ByteCount);
        (void)QuicStreamIndicateEvent(Stream, &Event);
    }
}

_IRQL_requires_max_(PASSIVE_LEVEL)
void
QuicSendBufferConnectionAdjust(
    _In_ QUIC_CONNECTION* Connection
    )
{
    if (Connection->SendBuffer.IdealBytes == QUIC_MAX_IDEAL_SEND_BUFFER_SIZE ||
        Connection->Streams.StreamTable == NULL) {
        return;
    }

    const uint64_t NewIdealBytes =
        QuicGetNextIdealBytes(
            QuicCongestionControlGetBytesInFlightMax(&Connection->CongestionControl));





    if (NewIdealBytes > Connection->SendBuffer.IdealBytes) {
        Connection->SendBuffer.IdealBytes = NewIdealBytes;

        CXPLAT_HASHTABLE_ENUMERATOR Enumerator;
        CXPLAT_HASHTABLE_ENTRY* Entry;
        CxPlatHashtableEnumerateBegin(Connection->Streams.StreamTable, &Enumerator);
        while ((Entry = CxPlatHashtableEnumerateNext(Connection->Streams.StreamTable, &Enumerator)) != NULL) {
            QUIC_STREAM* Stream = CXPLAT_CONTAINING_RECORD(Entry, QUIC_STREAM, TableEntry);
            if (Stream->Flags.SendEnabled) {
                QuicSendBufferStreamAdjust(Stream);
            }
        }
        CxPlatHashtableEnumerateEnd(Connection->Streams.StreamTable, &Enumerator);

        if (Connection->Settings.SendBufferingEnabled) {
            QuicSendBufferFill(Connection);
        }
    }
}

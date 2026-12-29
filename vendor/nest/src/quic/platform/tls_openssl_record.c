#include "platform_internal.h"
#include "tls_openssl_record.h"












void
QuicTlsReceiveRecordInner(
    _Inout_ QUIC_TLS_RECORD_STATE* State,
    _Outptr_result_buffer_maybenull_(*BytesRead)
        const unsigned char** Buf,
    _Out_ size_t* BytesRead
    )
{
    CXPLAT_DBG_ASSERT(State != NULL);
    CXPLAT_DBG_ASSERT(State->OutstandingLength == 0);

    *Buf = NULL;
    *BytesRead = 0;

    size_t Remaining = State->InputLength - State->InputOffset;
    if (Remaining < 4) {
        return;
    }

    const uint8_t* Message = State->InputBuffer + State->InputOffset;
    size_t MessageLength =
        4 + ((size_t)Message[1] << 16) +
            ((size_t)Message[2] << 8) +
            Message[3];
    if (MessageLength > Remaining) {
        return;
    }

    State->OutstandingLength = MessageLength;
    *Buf = Message;
    *BytesRead = MessageLength;
}















int
QuicTlsReleaseRecordInner(
    _Inout_ QUIC_TLS_RECORD_STATE* State,
    _In_ size_t BytesRead
    )
{
    CXPLAT_DBG_ASSERT(State != NULL);

    if (BytesRead > State->OutstandingLength) {
        return 0;
    }

    State->InputOffset += BytesRead;
    State->OutstandingLength -= BytesRead;
    return 1;
}

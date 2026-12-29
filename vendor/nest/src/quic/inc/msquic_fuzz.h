#pragma once

#if defined(__cplusplus)
extern "C" {
#endif

#define QUIC_FUZZ_BUFFER_MAX 0x1000






typedef
void
(*QUIC_FUZZ_SEND_CALLBACK_FN) (
    _Inout_ void *CallbackContext,
    _Inout_updates_bytes_(Length) uint8_t *Buffer,
    _In_ DWORD Length
    );





typedef
void
(*QUIC_FUZZ_RECV_CALLBACK_FN) (
    _Inout_ void *CallbackContext,
    _Inout_updates_bytes_(Length) uint8_t *Buffer,
    _In_ DWORD Length
    );






typedef
void
(*QUIC_FUZZ_INJECT_CALLBACK_FN) (
    _Inout_ void *CallbackContext,
    _In_ uint8_t *OriginalBuffer,
    _In_ uint32_t OriginalBufferLength,
    _In_ uint16_t HeaderLength,
    _Out_ uint8_t ** NewBuffer,
    _Out_ uint16_t *NewLength
    );





typedef
void
(*QUIC_FUZZ_ENCRYPT_CALLBACK_FN) (
    _Inout_ void *CallbackContext,
    _Inout_updates_bytes_(Length) uint8_t* Buffer,
    _In_ DWORD Length
    );





typedef struct QUIC_FUZZ_CONTEXT {
    QUIC_FUZZ_SEND_CALLBACK_FN SendCallback;
    QUIC_FUZZ_RECV_CALLBACK_FN RecvCallback;
    QUIC_FUZZ_INJECT_CALLBACK_FN InjectCallback;
    QUIC_FUZZ_ENCRYPT_CALLBACK_FN EncryptCallback;
    uint8_t RedirectDataPath;
    void *CallbackContext;




    void *Socket;
    void *RealSendMsg;
    void *RealRecvMsg;
} QUIC_FUZZ_CONTEXT;

extern QUIC_FUZZ_CONTEXT MsQuicFuzzerContext;











void
MsQuicFuzzInit(
    _Inout_ void *CallbackContext,
    _In_ uint8_t RedirectDataPath
    );




void
MsQuicFuzzRegisterSendCallback(
    _In_ QUIC_FUZZ_SEND_CALLBACK_FN Callback
    );




void
MsQuicFuzzRegisterRecvCallback(
    _In_ QUIC_FUZZ_RECV_CALLBACK_FN Callback
    );





void
MsQuicFuzzRegisterInjectCallback(
    _In_ QUIC_FUZZ_INJECT_CALLBACK_FN Callback
    );




void
MsQuicFuzzRegisterEncryptCallback(
    _In_ QUIC_FUZZ_ENCRYPT_CALLBACK_FN Callback
    );





void
MsQuicFuzzSimulateReceive(
    _In_ const QUIC_ADDR *SourceAddress,
    _In_reads_(PacketLength) uint8_t *PacketData,
    _In_ uint16_t PacketLength
    );

#if defined(__cplusplus)
}
#endif




TRACEPOINT_EVENT(CLOG_TLS_QUICTLS_C, OpenSslAlert,
    TP_ARGS(
        const void *, arg1,
        unsigned int, arg3,
        unsigned int, arg4),
    TP_FIELDS(
        ctf_integer_hex(uint64_t, arg1, (uint64_t)arg1)
        ctf_integer(unsigned int, arg3, arg3)
        ctf_integer(unsigned int, arg4, arg4)
    )
)



TRACEPOINT_EVENT(CLOG_TLS_QUICTLS_C, OpenSslQuicDataErrorStr,
    TP_ARGS(
        const void *, arg1,
        const char *, arg3),
    TP_FIELDS(
        ctf_integer_hex(uint64_t, arg1, (uint64_t)arg1)
        ctf_string(arg3, arg3)
    )
)



TRACEPOINT_EVENT(CLOG_TLS_QUICTLS_C, OpenSslHandshakeErrorStr,
    TP_ARGS(
        const void *, arg1,
        const char *, arg3,
        const char *, arg4,
        int, arg5),
    TP_FIELDS(
        ctf_integer_hex(uint64_t, arg1, (uint64_t)arg1)
        ctf_string(arg3, arg3)
        ctf_string(arg4, arg4)
        ctf_integer(int, arg5, arg5)
    )
)



TRACEPOINT_EVENT(CLOG_TLS_QUICTLS_C, OpenSslHandshakeError,
    TP_ARGS(
        const void *, arg1,
        int, arg3),
    TP_FIELDS(
        ctf_integer_hex(uint64_t, arg1, (uint64_t)arg1)
        ctf_integer(int, arg3, arg3)
    )
)



TRACEPOINT_EVENT(CLOG_TLS_QUICTLS_C, OpenSslAlpnNegotiationFailure,
    TP_ARGS(
        const void *, arg1),
    TP_FIELDS(
        ctf_integer_hex(uint64_t, arg1, (uint64_t)arg1)
    )
)



TRACEPOINT_EVENT(CLOG_TLS_QUICTLS_C, OpenSslInvalidAlpnLength,
    TP_ARGS(
        const void *, arg1),
    TP_FIELDS(
        ctf_integer_hex(uint64_t, arg1, (uint64_t)arg1)
    )
)



TRACEPOINT_EVENT(CLOG_TLS_QUICTLS_C, OpenSslNoMatchingAlpn,
    TP_ARGS(
        const void *, arg1),
    TP_FIELDS(
        ctf_integer_hex(uint64_t, arg1, (uint64_t)arg1)
    )
)



TRACEPOINT_EVENT(CLOG_TLS_QUICTLS_C, OpenSslMissingTransportParameters,
    TP_ARGS(
        const void *, arg1),
    TP_FIELDS(
        ctf_integer_hex(uint64_t, arg1, (uint64_t)arg1)
    )
)



TRACEPOINT_EVENT(CLOG_TLS_QUICTLS_C, OpenSslHandshakeDataStart,
    TP_ARGS(
        const void *, arg1,
        unsigned int, arg3),
    TP_FIELDS(
        ctf_integer_hex(uint64_t, arg1, (uint64_t)arg1)
        ctf_integer(unsigned int, arg3, arg3)
    )
)



TRACEPOINT_EVENT(CLOG_TLS_QUICTLS_C, OpenSsl1RttDataStart,
    TP_ARGS(
        const void *, arg1,
        unsigned int, arg3),
    TP_FIELDS(
        ctf_integer_hex(uint64_t, arg1, (uint64_t)arg1)
        ctf_integer(unsigned int, arg3, arg3)
    )
)



TRACEPOINT_EVENT(CLOG_TLS_QUICTLS_C, OpenSslOnRecvTicket,
    TP_ARGS(
        const void *, arg1,
        unsigned int, arg3),
    TP_FIELDS(
        ctf_integer_hex(uint64_t, arg1, (uint64_t)arg1)
        ctf_integer(unsigned int, arg3, arg3)
    )
)



TRACEPOINT_EVENT(CLOG_TLS_QUICTLS_C, OpenSslOnSetTicket,
    TP_ARGS(
        const void *, arg1,
        unsigned int, arg3),
    TP_FIELDS(
        ctf_integer_hex(uint64_t, arg1, (uint64_t)arg1)
        ctf_integer(unsigned int, arg3, arg3)
    )
)



TRACEPOINT_EVENT(CLOG_TLS_QUICTLS_C, OpenSslHandshakeComplete,
    TP_ARGS(
        const void *, arg1),
    TP_FIELDS(
        ctf_integer_hex(uint64_t, arg1, (uint64_t)arg1)
    )
)



TRACEPOINT_EVENT(CLOG_TLS_QUICTLS_C, OpenSslHandshakeResumed,
    TP_ARGS(
        const void *, arg1),
    TP_FIELDS(
        ctf_integer_hex(uint64_t, arg1, (uint64_t)arg1)
    )
)



TRACEPOINT_EVENT(CLOG_TLS_QUICTLS_C, OpenSslNewEncryptionSecrets,
    TP_ARGS(
        const void *, arg1,
        unsigned int, arg3),
    TP_FIELDS(
        ctf_integer_hex(uint64_t, arg1, (uint64_t)arg1)
        ctf_integer(unsigned int, arg3, arg3)
    )
)



TRACEPOINT_EVENT(CLOG_TLS_QUICTLS_C, OpenSslAddHandshakeData,
    TP_ARGS(
        const void *, arg1,
        unsigned long long, arg3,
        unsigned int, arg4),
    TP_FIELDS(
        ctf_integer_hex(uint64_t, arg1, (uint64_t)arg1)
        ctf_integer(uint64_t, arg3, arg3)
        ctf_integer(unsigned int, arg4, arg4)
    )
)



TRACEPOINT_EVENT(CLOG_TLS_QUICTLS_C, OpenSslTickedDecrypted,
    TP_ARGS(
        const void *, arg1,
        unsigned int, arg3),
    TP_FIELDS(
        ctf_integer_hex(uint64_t, arg1, (uint64_t)arg1)
        ctf_integer(unsigned int, arg3, arg3)
    )
)



TRACEPOINT_EVENT(CLOG_TLS_QUICTLS_C, OpenSslRecvTicketData,
    TP_ARGS(
        const void *, arg1,
        unsigned int, arg3),
    TP_FIELDS(
        ctf_integer_hex(uint64_t, arg1, (uint64_t)arg1)
        ctf_integer(unsigned int, arg3, arg3)
    )
)



TRACEPOINT_EVENT(CLOG_TLS_QUICTLS_C, OpenSslContextCreated,
    TP_ARGS(
        const void *, arg1),
    TP_FIELDS(
        ctf_integer_hex(uint64_t, arg1, (uint64_t)arg1)
    )
)



TRACEPOINT_EVENT(CLOG_TLS_QUICTLS_C, OpenSslContextCleaningUp,
    TP_ARGS(
        const void *, arg1),
    TP_FIELDS(
        ctf_integer_hex(uint64_t, arg1, (uint64_t)arg1)
    )
)



TRACEPOINT_EVENT(CLOG_TLS_QUICTLS_C, OpenSslSendTicketData,
    TP_ARGS(
        const void *, arg1,
        unsigned int, arg3),
    TP_FIELDS(
        ctf_integer_hex(uint64_t, arg1, (uint64_t)arg1)
        ctf_integer(unsigned int, arg3, arg3)
    )
)



TRACEPOINT_EVENT(CLOG_TLS_QUICTLS_C, OpenSslProcessData,
    TP_ARGS(
        const void *, arg1,
        unsigned int, arg3),
    TP_FIELDS(
        ctf_integer_hex(uint64_t, arg1, (uint64_t)arg1)
        ctf_integer(unsigned int, arg3, arg3)
    )
)



TRACEPOINT_EVENT(CLOG_TLS_QUICTLS_C, TlsError,
    TP_ARGS(
        const void *, arg2,
        const char *, arg3),
    TP_FIELDS(
        ctf_integer_hex(uint64_t, arg2, (uint64_t)arg2)
        ctf_string(arg3, arg3)
    )
)



TRACEPOINT_EVENT(CLOG_TLS_QUICTLS_C, LibraryError,
    TP_ARGS(
        const char *, arg2),
    TP_FIELDS(
        ctf_string(arg2, arg2)
    )
)



TRACEPOINT_EVENT(CLOG_TLS_QUICTLS_C, AllocFailure,
    TP_ARGS(
        const char *, arg2,
        unsigned long long, arg3),
    TP_FIELDS(
        ctf_string(arg2, arg2)
        ctf_integer(uint64_t, arg3, arg3)
    )
)



TRACEPOINT_EVENT(CLOG_TLS_QUICTLS_C, TlsErrorStatus,
    TP_ARGS(
        const void *, arg2,
        unsigned int, arg3,
        const char *, arg4),
    TP_FIELDS(
        ctf_integer_hex(uint64_t, arg2, (uint64_t)arg2)
        ctf_integer(unsigned int, arg3, arg3)
        ctf_string(arg4, arg4)
    )
)



TRACEPOINT_EVENT(CLOG_TLS_QUICTLS_C, LibraryErrorStatus,
    TP_ARGS(
        unsigned int, arg2,
        const char *, arg3),
    TP_FIELDS(
        ctf_integer(unsigned int, arg2, arg2)
        ctf_string(arg3, arg3)
    )
)

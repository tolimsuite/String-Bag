


TRACEPOINT_EVENT(CLOG_SELFSIGN_CAPI_C, CertFindCertificateFriendlyName,
    TP_ARGS(
),
    TP_FIELDS(
    )
)



TRACEPOINT_EVENT(CLOG_SELFSIGN_CAPI_C, CertWaitForCreationEvent,
    TP_ARGS(
        unsigned int, arg2,
        unsigned int, arg3),
    TP_FIELDS(
        ctf_integer(unsigned int, arg2, arg2)
        ctf_integer(unsigned int, arg3, arg3)
    )
)



TRACEPOINT_EVENT(CLOG_SELFSIGN_CAPI_C, CertCleanTestCerts,
    TP_ARGS(
        int, arg2,
        int, arg3),
    TP_FIELDS(
        ctf_integer(int, arg2, arg2)
        ctf_integer(int, arg3, arg3)
    )
)



TRACEPOINT_EVENT(CLOG_SELFSIGN_CAPI_C, CertOpenRsaKeySuccess,
    TP_ARGS(
),
    TP_FIELDS(
    )
)



TRACEPOINT_EVENT(CLOG_SELFSIGN_CAPI_C, CertCreateRsaKeySuccess,
    TP_ARGS(
),
    TP_FIELDS(
    )
)



TRACEPOINT_EVENT(CLOG_SELFSIGN_CAPI_C, CertCreationEventAlreadyCreated,
    TP_ARGS(
),
    TP_FIELDS(
    )
)



TRACEPOINT_EVENT(CLOG_SELFSIGN_CAPI_C, LibraryErrorStatus,
    TP_ARGS(
        unsigned int, arg2,
        const char *, arg3),
    TP_FIELDS(
        ctf_integer(unsigned int, arg2, arg2)
        ctf_string(arg3, arg3)
    )
)



TRACEPOINT_EVENT(CLOG_SELFSIGN_CAPI_C, AllocFailure,
    TP_ARGS(
        const char *, arg2,
        unsigned long long, arg3),
    TP_FIELDS(
        ctf_string(arg2, arg2)
        ctf_integer(uint64_t, arg3, arg3)
    )
)



TRACEPOINT_EVENT(CLOG_SELFSIGN_CAPI_C, LibraryError,
    TP_ARGS(
        const char *, arg2),
    TP_FIELDS(
        ctf_string(arg2, arg2)
    )
)




TRACEPOINT_EVENT(CLOG_CERT_CAPI_C, CertCapiVerifiedChain,
    TP_ARGS(
        unsigned int, arg3,
        unsigned int, arg4),
    TP_FIELDS(
        ctf_integer(unsigned int, arg3, arg3)
        ctf_integer(unsigned int, arg4, arg4)
    )
)



TRACEPOINT_EVENT(CLOG_CERT_CAPI_C, CertCapiParsedChain,
    TP_ARGS(
        unsigned int, arg2),
    TP_FIELDS(
        ctf_integer(unsigned int, arg2, arg2)
    )
)



TRACEPOINT_EVENT(CLOG_CERT_CAPI_C, CertCapiFormattedChain,
    TP_ARGS(
        unsigned int, arg2),
    TP_FIELDS(
        ctf_integer(unsigned int, arg2, arg2)
    )
)



TRACEPOINT_EVENT(CLOG_CERT_CAPI_C, CertCapiVerify,
    TP_ARGS(
        unsigned int, arg2),
    TP_FIELDS(
        ctf_integer(unsigned int, arg2, arg2)
    )
)



TRACEPOINT_EVENT(CLOG_CERT_CAPI_C, LibraryErrorStatus,
    TP_ARGS(
        unsigned int, arg2,
        const char *, arg3),
    TP_FIELDS(
        ctf_integer(unsigned int, arg2, arg2)
        ctf_string(arg3, arg3)
    )
)



TRACEPOINT_EVENT(CLOG_CERT_CAPI_C, LibraryError,
    TP_ARGS(
        const char *, arg2),
    TP_FIELDS(
        ctf_string(arg2, arg2)
    )
)



TRACEPOINT_EVENT(CLOG_CERT_CAPI_C, AllocFailure,
    TP_ARGS(
        const char *, arg2,
        unsigned long long, arg3),
    TP_FIELDS(
        ctf_string(arg2, arg2)
        ctf_integer(uint64_t, arg3, arg3)
    )
)

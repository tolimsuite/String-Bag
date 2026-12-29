


TRACEPOINT_EVENT(CLOG_SELFSIGN_OPENSSL_C, LibraryError,
    TP_ARGS(
        const char *, arg2),
    TP_FIELDS(
        ctf_string(arg2, arg2)
    )
)

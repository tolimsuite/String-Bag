


TRACEPOINT_EVENT(CLOG_PLATFORM_POSIX_C, PlatformThreadCreateFailed,
    TP_ARGS(
),
    TP_FIELDS(
    )
)



TRACEPOINT_EVENT(CLOG_PLATFORM_POSIX_C, PosixLoaded,
    TP_ARGS(
),
    TP_FIELDS(
    )
)



TRACEPOINT_EVENT(CLOG_PLATFORM_POSIX_C, PosixUnloaded,
    TP_ARGS(
),
    TP_FIELDS(
    )
)



TRACEPOINT_EVENT(CLOG_PLATFORM_POSIX_C, PosixInitialized,
    TP_ARGS(
        unsigned long long, arg2),
    TP_FIELDS(
        ctf_integer(uint64_t, arg2, arg2)
    )
)



TRACEPOINT_EVENT(CLOG_PLATFORM_POSIX_C, PosixUninitialized,
    TP_ARGS(
),
    TP_FIELDS(
    )
)



TRACEPOINT_EVENT(CLOG_PLATFORM_POSIX_C, LibraryErrorStatus,
    TP_ARGS(
        unsigned int, arg2,
        const char *, arg3),
    TP_FIELDS(
        ctf_integer(unsigned int, arg2, arg2)
        ctf_string(arg3, arg3)
    )
)



TRACEPOINT_EVENT(CLOG_PLATFORM_POSIX_C, LibraryError,
    TP_ARGS(
        const char *, arg2),
    TP_FIELDS(
        ctf_string(arg2, arg2)
    )
)



TRACEPOINT_EVENT(CLOG_PLATFORM_POSIX_C, AllocFailure,
    TP_ARGS(
        const char *, arg2,
        unsigned long long, arg3),
    TP_FIELDS(
        ctf_string(arg2, arg2)
        ctf_integer(uint64_t, arg3, arg3)
    )
)



TRACEPOINT_EVENT(CLOG_PLATFORM_POSIX_C, LibraryAssert,
    TP_ARGS(
        unsigned int, arg2,
        const char *, arg3,
        const char *, arg4),
    TP_FIELDS(
        ctf_integer(unsigned int, arg2, arg2)
        ctf_string(arg3, arg3)
        ctf_string(arg4, arg4)
    )
)




TRACEPOINT_EVENT(CLOG_PATH_C, ActivePathCidAssignmentFailed,
    TP_ARGS(
        const void *, arg1,
        unsigned int, arg3),
    TP_FIELDS(
        ctf_integer_hex(uint64_t, arg1, (uint64_t)arg1)
        ctf_integer(unsigned int, arg3, arg3)
    )
)



TRACEPOINT_EVENT(CLOG_PATH_C, NonActivePathCidRetired,
    TP_ARGS(
        const void *, arg1),
    TP_FIELDS(
        ctf_integer_hex(uint64_t, arg1, (uint64_t)arg1)
    )
)



TRACEPOINT_EVENT(CLOG_PATH_C, PathActiveFallback,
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



TRACEPOINT_EVENT(CLOG_PATH_C, PathQeoEnabled,
    TP_ARGS(
        const void *, arg1,
        unsigned int, arg3),
    TP_FIELDS(
        ctf_integer_hex(uint64_t, arg1, (uint64_t)arg1)
        ctf_integer(unsigned int, arg3, arg3)
    )
)



TRACEPOINT_EVENT(CLOG_PATH_C, PathQeoDisabled,
    TP_ARGS(
        const void *, arg1,
        unsigned int, arg3),
    TP_FIELDS(
        ctf_integer_hex(uint64_t, arg1, (uint64_t)arg1)
        ctf_integer(unsigned int, arg3, arg3)
    )
)



TRACEPOINT_EVENT(CLOG_PATH_C, IndicatePeerAddrChanged,
    TP_ARGS(
        const void *, arg1),
    TP_FIELDS(
        ctf_integer_hex(uint64_t, arg1, (uint64_t)arg1)
    )
)



TRACEPOINT_EVENT(CLOG_PATH_C, ConnPathInitialized,
    TP_ARGS(
        const void *, arg2,
        unsigned int, arg3),
    TP_FIELDS(
        ctf_integer_hex(uint64_t, arg2, (uint64_t)arg2)
        ctf_integer(unsigned int, arg3, arg3)
    )
)



TRACEPOINT_EVENT(CLOG_PATH_C, ConnRemoteAddrAdded,
    TP_ARGS(
        const void *, arg2,
        unsigned int, arg3_len,
        const void *, arg3),
    TP_FIELDS(
        ctf_integer_hex(uint64_t, arg2, (uint64_t)arg2)
        ctf_integer(unsigned int, arg3_len, arg3_len)
        ctf_sequence(char, arg3, arg3, unsigned int, arg3_len)
    )
)



TRACEPOINT_EVENT(CLOG_PATH_C, ConnPathRemoved,
    TP_ARGS(
        const void *, arg2,
        unsigned int, arg3),
    TP_FIELDS(
        ctf_integer_hex(uint64_t, arg2, (uint64_t)arg2)
        ctf_integer(unsigned int, arg3, arg3)
    )
)



TRACEPOINT_EVENT(CLOG_PATH_C, ConnError,
    TP_ARGS(
        const void *, arg2,
        const char *, arg3),
    TP_FIELDS(
        ctf_integer_hex(uint64_t, arg2, (uint64_t)arg2)
        ctf_string(arg3, arg3)
    )
)



TRACEPOINT_EVENT(CLOG_PATH_C, ConnPathValidated,
    TP_ARGS(
        const void *, arg2,
        unsigned int, arg3,
        unsigned char, arg4),
    TP_FIELDS(
        ctf_integer_hex(uint64_t, arg2, (uint64_t)arg2)
        ctf_integer(unsigned int, arg3, arg3)
        ctf_integer(unsigned char, arg4, arg4)
    )
)



TRACEPOINT_EVENT(CLOG_PATH_C, ConnPathActive,
    TP_ARGS(
        const void *, arg2,
        unsigned int, arg3,
        unsigned char, arg4),
    TP_FIELDS(
        ctf_integer_hex(uint64_t, arg2, (uint64_t)arg2)
        ctf_integer(unsigned int, arg3, arg3)
        ctf_integer(unsigned char, arg4, arg4)
    )
)

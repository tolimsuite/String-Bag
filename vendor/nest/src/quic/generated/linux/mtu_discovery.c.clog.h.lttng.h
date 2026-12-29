


TRACEPOINT_EVENT(CLOG_MTU_DISCOVERY_C, MtuSearchComplete,
    TP_ARGS(
        const void *, arg1,
        unsigned int, arg3,
        unsigned short, arg4),
    TP_FIELDS(
        ctf_integer_hex(uint64_t, arg1, (uint64_t)arg1)
        ctf_integer(unsigned int, arg3, arg3)
        ctf_integer(unsigned short, arg4, arg4)
    )
)



TRACEPOINT_EVENT(CLOG_MTU_DISCOVERY_C, MtuSearching,
    TP_ARGS(
        const void *, arg1,
        unsigned int, arg3,
        unsigned short, arg4),
    TP_FIELDS(
        ctf_integer_hex(uint64_t, arg1, (uint64_t)arg1)
        ctf_integer(unsigned int, arg3, arg3)
        ctf_integer(unsigned short, arg4, arg4)
    )
)



TRACEPOINT_EVENT(CLOG_MTU_DISCOVERY_C, MtuPathInitialized,
    TP_ARGS(
        const void *, arg1,
        unsigned int, arg3,
        unsigned int, arg4,
        unsigned int, arg5),
    TP_FIELDS(
        ctf_integer_hex(uint64_t, arg1, (uint64_t)arg1)
        ctf_integer(unsigned int, arg3, arg3)
        ctf_integer(unsigned int, arg4, arg4)
        ctf_integer(unsigned int, arg5, arg5)
    )
)



TRACEPOINT_EVENT(CLOG_MTU_DISCOVERY_C, PathMtuUpdated,
    TP_ARGS(
        const void *, arg1,
        unsigned int, arg3,
        unsigned short, arg4),
    TP_FIELDS(
        ctf_integer_hex(uint64_t, arg1, (uint64_t)arg1)
        ctf_integer(unsigned int, arg3, arg3)
        ctf_integer(unsigned short, arg4, arg4)
    )
)



TRACEPOINT_EVENT(CLOG_MTU_DISCOVERY_C, MtuDiscarded,
    TP_ARGS(
        const void *, arg1,
        unsigned int, arg3,
        unsigned int, arg4,
        unsigned int, arg5),
    TP_FIELDS(
        ctf_integer_hex(uint64_t, arg1, (uint64_t)arg1)
        ctf_integer(unsigned int, arg3, arg3)
        ctf_integer(unsigned int, arg4, arg4)
        ctf_integer(unsigned int, arg5, arg5)
    )
)



TRACEPOINT_EVENT(CLOG_MTU_DISCOVERY_C, MtuIncorrectSize,
    TP_ARGS(
        const void *, arg1,
        unsigned int, arg3,
        unsigned int, arg4,
        unsigned int, arg5),
    TP_FIELDS(
        ctf_integer_hex(uint64_t, arg1, (uint64_t)arg1)
        ctf_integer(unsigned int, arg3, arg3)
        ctf_integer(unsigned int, arg4, arg4)
        ctf_integer(unsigned int, arg5, arg5)
    )
)




TRACEPOINT_EVENT(CLOG_LOOKUP_C, LookupCidFound,
    TP_ARGS(
        const void *, arg2,
        unsigned int, arg3,
        const void *, arg4),
    TP_FIELDS(
        ctf_integer_hex(uint64_t, arg2, (uint64_t)arg2)
        ctf_integer(unsigned int, arg3, arg3)
        ctf_integer_hex(uint64_t, arg4, (uint64_t)arg4)
    )
)



TRACEPOINT_EVENT(CLOG_LOOKUP_C, LookupCidNotFound,
    TP_ARGS(
        const void *, arg2,
        unsigned int, arg3),
    TP_FIELDS(
        ctf_integer_hex(uint64_t, arg2, (uint64_t)arg2)
        ctf_integer(unsigned int, arg3, arg3)
    )
)



TRACEPOINT_EVENT(CLOG_LOOKUP_C, LookupRemoteHashFound,
    TP_ARGS(
        const void *, arg2,
        unsigned int, arg3,
        const void *, arg4),
    TP_FIELDS(
        ctf_integer_hex(uint64_t, arg2, (uint64_t)arg2)
        ctf_integer(unsigned int, arg3, arg3)
        ctf_integer_hex(uint64_t, arg4, (uint64_t)arg4)
    )
)



TRACEPOINT_EVENT(CLOG_LOOKUP_C, LookupRemoteHashNotFound,
    TP_ARGS(
        const void *, arg2,
        unsigned int, arg3),
    TP_FIELDS(
        ctf_integer_hex(uint64_t, arg2, (uint64_t)arg2)
        ctf_integer(unsigned int, arg3, arg3)
    )
)



TRACEPOINT_EVENT(CLOG_LOOKUP_C, LookupCidInsert,
    TP_ARGS(
        const void *, arg2,
        const void *, arg3,
        unsigned int, arg4),
    TP_FIELDS(
        ctf_integer_hex(uint64_t, arg2, (uint64_t)arg2)
        ctf_integer_hex(uint64_t, arg3, (uint64_t)arg3)
        ctf_integer(unsigned int, arg4, arg4)
    )
)



TRACEPOINT_EVENT(CLOG_LOOKUP_C, LookupRemoteHashInsert,
    TP_ARGS(
        const void *, arg2,
        const void *, arg3,
        unsigned int, arg4),
    TP_FIELDS(
        ctf_integer_hex(uint64_t, arg2, (uint64_t)arg2)
        ctf_integer_hex(uint64_t, arg3, (uint64_t)arg3)
        ctf_integer(unsigned int, arg4, arg4)
    )
)



TRACEPOINT_EVENT(CLOG_LOOKUP_C, LookupCidRemoved,
    TP_ARGS(
        const void *, arg2,
        const void *, arg3),
    TP_FIELDS(
        ctf_integer_hex(uint64_t, arg2, (uint64_t)arg2)
        ctf_integer_hex(uint64_t, arg3, (uint64_t)arg3)
    )
)

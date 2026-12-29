


TRACEPOINT_EVENT(CLOG_NMRPROVIDER_C, ProviderAttachClient,
    TP_ARGS(
        const void *, arg2,
        unsigned short, arg3,
        unsigned short, arg4,
        unsigned int, arg5,
        unsigned int, arg6,
        unsigned int, arg7,
        unsigned int, arg8,
        unsigned long long, arg9),
    TP_FIELDS(
        ctf_integer_hex(uint64_t, arg2, (uint64_t)arg2)
        ctf_integer(unsigned short, arg3, arg3)
        ctf_integer(unsigned short, arg4, arg4)
        ctf_integer(unsigned int, arg5, arg5)
        ctf_integer(unsigned int, arg6, arg6)
        ctf_integer(unsigned int, arg7, arg7)
        ctf_integer(unsigned int, arg8, arg8)
        ctf_integer(uint64_t, arg9, arg9)
    )
)



TRACEPOINT_EVENT(CLOG_NMRPROVIDER_C, ProviderDetachClient,
    TP_ARGS(
        const void *, arg2),
    TP_FIELDS(
        ctf_integer_hex(uint64_t, arg2, (uint64_t)arg2)
    )
)



TRACEPOINT_EVENT(CLOG_NMRPROVIDER_C, LibraryErrorStatus,
    TP_ARGS(
        unsigned int, arg2,
        const char *, arg3),
    TP_FIELDS(
        ctf_integer(unsigned int, arg2, arg2)
        ctf_string(arg3, arg3)
    )
)

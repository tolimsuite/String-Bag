


TRACEPOINT_EVENT(CLOG_INTEROP_CPP, InteropTestStart,
    TP_ARGS(
        const char *, arg2,
        unsigned short, arg3,
        unsigned int, arg4),
    TP_FIELDS(
        ctf_string(arg2, arg2)
        ctf_integer(unsigned short, arg3, arg3)
        ctf_integer(unsigned int, arg4, arg4)
    )
)



TRACEPOINT_EVENT(CLOG_INTEROP_CPP, InteropTestStop,
    TP_ARGS(
        const char *, arg2,
        unsigned short, arg3,
        unsigned int, arg4,
        const char *, arg5,
        const char *, arg6),
    TP_FIELDS(
        ctf_string(arg2, arg2)
        ctf_integer(unsigned short, arg3, arg3)
        ctf_integer(unsigned int, arg4, arg4)
        ctf_string(arg5, arg5)
        ctf_string(arg6, arg6)
    )
)

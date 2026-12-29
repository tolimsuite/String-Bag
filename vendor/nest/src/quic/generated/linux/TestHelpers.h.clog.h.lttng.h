


TRACEPOINT_EVENT(CLOG_TESTHELPERS_H, TestScopeEntry,
    TP_ARGS(
        const char *, arg2),
    TP_FIELDS(
        ctf_string(arg2, arg2)
    )
)



TRACEPOINT_EVENT(CLOG_TESTHELPERS_H, TestScopeExit,
    TP_ARGS(
        const char *, arg2),
    TP_FIELDS(
        ctf_string(arg2, arg2)
    )
)



TRACEPOINT_EVENT(CLOG_TESTHELPERS_H, TestHookRegister,
    TP_ARGS(
),
    TP_FIELDS(
    )
)



TRACEPOINT_EVENT(CLOG_TESTHELPERS_H, TestHookUnregistering,
    TP_ARGS(
),
    TP_FIELDS(
    )
)



TRACEPOINT_EVENT(CLOG_TESTHELPERS_H, TestHookUnregistered,
    TP_ARGS(
),
    TP_FIELDS(
    )
)



TRACEPOINT_EVENT(CLOG_TESTHELPERS_H, TestPortReservation,
    TP_ARGS(
        unsigned int, arg2,
        int, arg3),
    TP_FIELDS(
        ctf_integer(unsigned int, arg2, arg2)
        ctf_integer(int, arg3, arg3)
    )
)



TRACEPOINT_EVENT(CLOG_TESTHELPERS_H, TestHookDropPacketRandom,
    TP_ARGS(
),
    TP_FIELDS(
    )
)



TRACEPOINT_EVENT(CLOG_TESTHELPERS_H, TestHookDropPacketSelective,
    TP_ARGS(
),
    TP_FIELDS(
    )
)



TRACEPOINT_EVENT(CLOG_TESTHELPERS_H, TestHookDropPacketNth,
    TP_ARGS(
),
    TP_FIELDS(
    )
)



TRACEPOINT_EVENT(CLOG_TESTHELPERS_H, TestHookDropPacketBitmap,
    TP_ARGS(
),
    TP_FIELDS(
    )
)



TRACEPOINT_EVENT(CLOG_TESTHELPERS_H, TestHookReplaceAddrRecv,
    TP_ARGS(
        unsigned short, arg2,
        unsigned short, arg3),
    TP_FIELDS(
        ctf_integer(unsigned short, arg2, arg2)
        ctf_integer(unsigned short, arg3, arg3)
    )
)



TRACEPOINT_EVENT(CLOG_TESTHELPERS_H, TestHookReplaceAddrSend,
    TP_ARGS(
        unsigned short, arg2,
        unsigned short, arg3),
    TP_FIELDS(
        ctf_integer(unsigned short, arg2, arg2)
        ctf_integer(unsigned short, arg3, arg3)
    )
)



TRACEPOINT_EVENT(CLOG_TESTHELPERS_H, TestHookDropOldAddrSend,
    TP_ARGS(
),
    TP_FIELDS(
    )
)



TRACEPOINT_EVENT(CLOG_TESTHELPERS_H, TestHookDropLimitAddrRecv,
    TP_ARGS(
),
    TP_FIELDS(
    )
)



TRACEPOINT_EVENT(CLOG_TESTHELPERS_H, TestHookDropLimitAddrSend,
    TP_ARGS(
),
    TP_FIELDS(
    )
)



TRACEPOINT_EVENT(CLOG_TESTHELPERS_H, TestHookReplaceCreateSend,
    TP_ARGS(
        unsigned short, arg2,
        unsigned short, arg3),
    TP_FIELDS(
        ctf_integer(unsigned short, arg2, arg2)
        ctf_integer(unsigned short, arg3, arg3)
    )
)

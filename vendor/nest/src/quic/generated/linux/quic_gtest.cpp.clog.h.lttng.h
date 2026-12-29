


TRACEPOINT_EVENT(CLOG_QUIC_GTEST_CPP, TestCaseStart,
    TP_ARGS(
        const char *, arg2),
    TP_FIELDS(
        ctf_string(arg2, arg2)
    )
)



TRACEPOINT_EVENT(CLOG_QUIC_GTEST_CPP, TestCaseEnd,
    TP_ARGS(
        const char *, arg2),
    TP_FIELDS(
        ctf_string(arg2, arg2)
    )
)



TRACEPOINT_EVENT(CLOG_QUIC_GTEST_CPP, TestCaseTStart,
    TP_ARGS(
        const char *, arg2,
        const char *, arg3),
    TP_FIELDS(
        ctf_string(arg2, arg2)
        ctf_string(arg3, arg3)
    )
)



TRACEPOINT_EVENT(CLOG_QUIC_GTEST_CPP, TestCaseTEnd,
    TP_ARGS(
        const char *, arg2),
    TP_FIELDS(
        ctf_string(arg2, arg2)
    )
)



TRACEPOINT_EVENT(CLOG_QUIC_GTEST_CPP, TestLogFailure,
    TP_ARGS(
        const char *, arg2,
        int, arg3,
        const char *, arg4),
    TP_FIELDS(
        ctf_string(arg2, arg2)
        ctf_integer(int, arg3, arg3)
        ctf_string(arg4, arg4)
    )
)

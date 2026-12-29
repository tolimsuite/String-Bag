


TRACEPOINT_EVENT(CLOG_STREAM_RECV_C, ReliableResetNotNegotiatedError,
    TP_ARGS(
        const void *, arg1),
    TP_FIELDS(
        ctf_integer_hex(uint64_t, arg1, (uint64_t)arg1)
    )
)



TRACEPOINT_EVENT(CLOG_STREAM_RECV_C, ResetEarly,
    TP_ARGS(
        const void *, arg1),
    TP_FIELDS(
        ctf_integer_hex(uint64_t, arg1, (uint64_t)arg1)
    )
)



TRACEPOINT_EVENT(CLOG_STREAM_RECV_C, ResetTooBig,
    TP_ARGS(
        const void *, arg1),
    TP_FIELDS(
        ctf_integer_hex(uint64_t, arg1, (uint64_t)arg1)
    )
)



TRACEPOINT_EVENT(CLOG_STREAM_RECV_C, ReceiveTooBig,
    TP_ARGS(
        const void *, arg1),
    TP_FIELDS(
        ctf_integer_hex(uint64_t, arg1, (uint64_t)arg1)
    )
)



TRACEPOINT_EVENT(CLOG_STREAM_RECV_C, ReceiveBeyondFlowControl,
    TP_ARGS(
        const void *, arg1),
    TP_FIELDS(
        ctf_integer_hex(uint64_t, arg1, (uint64_t)arg1)
    )
)



TRACEPOINT_EVENT(CLOG_STREAM_RECV_C, RemoteCloseReset,
    TP_ARGS(
        const void *, arg1),
    TP_FIELDS(
        ctf_integer_hex(uint64_t, arg1, (uint64_t)arg1)
    )
)



TRACEPOINT_EVENT(CLOG_STREAM_RECV_C, ReliableRecvOffsetSet,
    TP_ARGS(
        const void *, arg1,
        unsigned long long, arg3),
    TP_FIELDS(
        ctf_integer_hex(uint64_t, arg1, (uint64_t)arg1)
        ctf_integer(uint64_t, arg3, arg3)
    )
)



TRACEPOINT_EVENT(CLOG_STREAM_RECV_C, LocalCloseStopSending,
    TP_ARGS(
        const void *, arg1),
    TP_FIELDS(
        ctf_integer_hex(uint64_t, arg1, (uint64_t)arg1)
    )
)



TRACEPOINT_EVENT(CLOG_STREAM_RECV_C, TreatFinAsReset,
    TP_ARGS(
        const void *, arg1),
    TP_FIELDS(
        ctf_integer_hex(uint64_t, arg1, (uint64_t)arg1)
    )
)



TRACEPOINT_EVENT(CLOG_STREAM_RECV_C, QueueRecvFlush,
    TP_ARGS(
        const void *, arg1),
    TP_FIELDS(
        ctf_integer_hex(uint64_t, arg1, (uint64_t)arg1)
    )
)



TRACEPOINT_EVENT(CLOG_STREAM_RECV_C, IndicatePeerSendAbort,
    TP_ARGS(
        const void *, arg1,
        unsigned long long, arg3),
    TP_FIELDS(
        ctf_integer_hex(uint64_t, arg1, (uint64_t)arg1)
        ctf_integer(uint64_t, arg3, arg3)
    )
)



TRACEPOINT_EVENT(CLOG_STREAM_RECV_C, IndicatePeerReceiveAborted,
    TP_ARGS(
        const void *, arg1,
        unsigned long long, arg3),
    TP_FIELDS(
        ctf_integer_hex(uint64_t, arg1, (uint64_t)arg1)
        ctf_integer(uint64_t, arg3, arg3)
    )
)



TRACEPOINT_EVENT(CLOG_STREAM_RECV_C, IgnoreRecvAfterClose,
    TP_ARGS(
        const void *, arg1),
    TP_FIELDS(
        ctf_integer_hex(uint64_t, arg1, (uint64_t)arg1)
    )
)



TRACEPOINT_EVENT(CLOG_STREAM_RECV_C, IgnoreRecvAfterAbort,
    TP_ARGS(
        const void *, arg1),
    TP_FIELDS(
        ctf_integer_hex(uint64_t, arg1, (uint64_t)arg1)
    )
)



TRACEPOINT_EVENT(CLOG_STREAM_RECV_C, FlowControlExhausted,
    TP_ARGS(
        const void *, arg1),
    TP_FIELDS(
        ctf_integer_hex(uint64_t, arg1, (uint64_t)arg1)
    )
)



TRACEPOINT_EVENT(CLOG_STREAM_RECV_C, Receive,
    TP_ARGS(
        const void *, arg1,
        unsigned short, arg3,
        unsigned long long, arg4,
        unsigned char, arg5),
    TP_FIELDS(
        ctf_integer_hex(uint64_t, arg1, (uint64_t)arg1)
        ctf_integer(unsigned short, arg3, arg3)
        ctf_integer(uint64_t, arg4, arg4)
        ctf_integer(unsigned char, arg5, arg5)
    )
)



TRACEPOINT_EVENT(CLOG_STREAM_RECV_C, RemoteBlocked,
    TP_ARGS(
        const void *, arg1,
        unsigned long long, arg3),
    TP_FIELDS(
        ctf_integer_hex(uint64_t, arg1, (uint64_t)arg1)
        ctf_integer(uint64_t, arg3, arg3)
    )
)



TRACEPOINT_EVENT(CLOG_STREAM_RECV_C, IncreaseRxBuffer,
    TP_ARGS(
        const void *, arg1,
        unsigned int, arg3,
        unsigned long long, arg4,
        unsigned long long, arg5,
        unsigned long long, arg6),
    TP_FIELDS(
        ctf_integer_hex(uint64_t, arg1, (uint64_t)arg1)
        ctf_integer(unsigned int, arg3, arg3)
        ctf_integer(uint64_t, arg4, arg4)
        ctf_integer(uint64_t, arg5, arg5)
        ctf_integer(uint64_t, arg6, arg6)
    )
)



TRACEPOINT_EVENT(CLOG_STREAM_RECV_C, UpdateFlowControl,
    TP_ARGS(
        const void *, arg1),
    TP_FIELDS(
        ctf_integer_hex(uint64_t, arg1, (uint64_t)arg1)
    )
)



TRACEPOINT_EVENT(CLOG_STREAM_RECV_C, IgnoreRecvFlush,
    TP_ARGS(
        const void *, arg1),
    TP_FIELDS(
        ctf_integer_hex(uint64_t, arg1, (uint64_t)arg1)
    )
)



TRACEPOINT_EVENT(CLOG_STREAM_RECV_C, IndicatePeerSendShutdown,
    TP_ARGS(
        const void *, arg1),
    TP_FIELDS(
        ctf_integer_hex(uint64_t, arg1, (uint64_t)arg1)
    )
)



TRACEPOINT_EVENT(CLOG_STREAM_RECV_C, StreamRecvState,
    TP_ARGS(
        const void *, arg2,
        unsigned char, arg3),
    TP_FIELDS(
        ctf_integer_hex(uint64_t, arg2, (uint64_t)arg2)
        ctf_integer(unsigned char, arg3, arg3)
    )
)



TRACEPOINT_EVENT(CLOG_STREAM_RECV_C, AllocFailure,
    TP_ARGS(
        const char *, arg2,
        unsigned long long, arg3),
    TP_FIELDS(
        ctf_string(arg2, arg2)
        ctf_integer(uint64_t, arg3, arg3)
    )
)



TRACEPOINT_EVENT(CLOG_STREAM_RECV_C, StreamError,
    TP_ARGS(
        const void *, arg2,
        const char *, arg3),
    TP_FIELDS(
        ctf_integer_hex(uint64_t, arg2, (uint64_t)arg2)
        ctf_string(arg3, arg3)
    )
)



TRACEPOINT_EVENT(CLOG_STREAM_RECV_C, StreamReceiveFrame,
    TP_ARGS(
        const void *, arg2,
        unsigned long long, arg3),
    TP_FIELDS(
        ctf_integer_hex(uint64_t, arg2, (uint64_t)arg2)
        ctf_integer(uint64_t, arg3, arg3)
    )
)



TRACEPOINT_EVENT(CLOG_STREAM_RECV_C, StreamReceiveFrameComplete,
    TP_ARGS(
        const void *, arg2),
    TP_FIELDS(
        ctf_integer_hex(uint64_t, arg2, (uint64_t)arg2)
    )
)



TRACEPOINT_EVENT(CLOG_STREAM_RECV_C, StreamAppReceive,
    TP_ARGS(
        const void *, arg2,
        unsigned long long, arg3,
        unsigned int, arg4,
        unsigned int, arg5),
    TP_FIELDS(
        ctf_integer_hex(uint64_t, arg2, (uint64_t)arg2)
        ctf_integer(uint64_t, arg3, arg3)
        ctf_integer(unsigned int, arg4, arg4)
        ctf_integer(unsigned int, arg5, arg5)
    )
)



TRACEPOINT_EVENT(CLOG_STREAM_RECV_C, StreamAppReceiveComplete,
    TP_ARGS(
        const void *, arg2,
        unsigned long long, arg3),
    TP_FIELDS(
        ctf_integer_hex(uint64_t, arg2, (uint64_t)arg2)
        ctf_integer(uint64_t, arg3, arg3)
    )
)

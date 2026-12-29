


TRACEPOINT_EVENT(CLOG_PACKET_BUILDER_C, NoSrcCidAvailable,
    TP_ARGS(
        const void *, arg1),
    TP_FIELDS(
        ctf_integer_hex(uint64_t, arg1, (uint64_t)arg1)
    )
)



TRACEPOINT_EVENT(CLOG_PACKET_BUILDER_C, SkipPacketNumber,
    TP_ARGS(
        const void *, arg1,
        unsigned long long, arg3),
    TP_FIELDS(
        ctf_integer_hex(uint64_t, arg1, (uint64_t)arg1)
        ctf_integer(uint64_t, arg3, arg3)
    )
)



TRACEPOINT_EVENT(CLOG_PACKET_BUILDER_C, GetPacketTypeFailure,
    TP_ARGS(
        const void *, arg1,
        unsigned int, arg3),
    TP_FIELDS(
        ctf_integer_hex(uint64_t, arg1, (uint64_t)arg1)
        ctf_integer(unsigned int, arg3, arg3)
    )
)



TRACEPOINT_EVENT(CLOG_PACKET_BUILDER_C, PacketBuilderSendBatch,
    TP_ARGS(
        const void *, arg1,
        unsigned short, arg3),
    TP_FIELDS(
        ctf_integer_hex(uint64_t, arg1, (uint64_t)arg1)
        ctf_integer(unsigned short, arg3, arg3)
    )
)



TRACEPOINT_EVENT(CLOG_PACKET_BUILDER_C, ConnError,
    TP_ARGS(
        const void *, arg2,
        const char *, arg3),
    TP_FIELDS(
        ctf_integer_hex(uint64_t, arg2, (uint64_t)arg2)
        ctf_string(arg3, arg3)
    )
)



TRACEPOINT_EVENT(CLOG_PACKET_BUILDER_C, AllocFailure,
    TP_ARGS(
        const char *, arg2,
        unsigned long long, arg3),
    TP_FIELDS(
        ctf_string(arg2, arg2)
        ctf_integer(uint64_t, arg3, arg3)
    )
)



TRACEPOINT_EVENT(CLOG_PACKET_BUILDER_C, PacketCreated,
    TP_ARGS(
        unsigned long long, arg2,
        unsigned long long, arg3),
    TP_FIELDS(
        ctf_integer(uint64_t, arg2, arg2)
        ctf_integer(uint64_t, arg3, arg3)
    )
)



TRACEPOINT_EVENT(CLOG_PACKET_BUILDER_C, PacketEncrypt,
    TP_ARGS(
        unsigned long long, arg2),
    TP_FIELDS(
        ctf_integer(uint64_t, arg2, arg2)
    )
)



TRACEPOINT_EVENT(CLOG_PACKET_BUILDER_C, PacketFinalize,
    TP_ARGS(
        unsigned long long, arg2),
    TP_FIELDS(
        ctf_integer(uint64_t, arg2, arg2)
    )
)



TRACEPOINT_EVENT(CLOG_PACKET_BUILDER_C, ConnErrorStatus,
    TP_ARGS(
        const void *, arg2,
        unsigned int, arg3,
        const char *, arg4),
    TP_FIELDS(
        ctf_integer_hex(uint64_t, arg2, (uint64_t)arg2)
        ctf_integer(unsigned int, arg3, arg3)
        ctf_string(arg4, arg4)
    )
)



TRACEPOINT_EVENT(CLOG_PACKET_BUILDER_C, ConnPacketSent,
    TP_ARGS(
        const void *, arg2,
        unsigned long long, arg3,
        unsigned char, arg4,
        unsigned short, arg5),
    TP_FIELDS(
        ctf_integer_hex(uint64_t, arg2, (uint64_t)arg2)
        ctf_integer(uint64_t, arg3, arg3)
        ctf_integer(unsigned char, arg4, arg4)
        ctf_integer(unsigned short, arg5, arg5)
    )
)



TRACEPOINT_EVENT(CLOG_PACKET_BUILDER_C, PacketBatchSent,
    TP_ARGS(
        unsigned long long, arg2),
    TP_FIELDS(
        ctf_integer(uint64_t, arg2, arg2)
    )
)

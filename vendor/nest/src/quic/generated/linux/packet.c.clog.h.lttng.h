


TRACEPOINT_EVENT(CLOG_PACKET_C, LogPacketVersionNegotiation,
    TP_ARGS(
        unsigned char, arg2,
        unsigned char, arg3,
        const char *, arg4,
        const char *, arg5,
        unsigned short, arg6),
    TP_FIELDS(
        ctf_integer(unsigned char, arg2, arg2)
        ctf_integer(unsigned char, arg3, arg3)
        ctf_string(arg4, arg4)
        ctf_string(arg5, arg5)
        ctf_integer(unsigned short, arg6, arg6)
    )
)



TRACEPOINT_EVENT(CLOG_PACKET_C, LogPacketVersionNegotiationVersion,
    TP_ARGS(
        unsigned char, arg2,
        unsigned char, arg3,
        unsigned int, arg4),
    TP_FIELDS(
        ctf_integer(unsigned char, arg2, arg2)
        ctf_integer(unsigned char, arg3, arg3)
        ctf_integer(unsigned int, arg4, arg4)
    )
)



TRACEPOINT_EVENT(CLOG_PACKET_C, LogPacketRetry,
    TP_ARGS(
        unsigned char, arg2,
        unsigned char, arg3,
        unsigned int, arg4,
        const char *, arg5,
        const char *, arg6,
        unsigned short, arg7),
    TP_FIELDS(
        ctf_integer(unsigned char, arg2, arg2)
        ctf_integer(unsigned char, arg3, arg3)
        ctf_integer(unsigned int, arg4, arg4)
        ctf_string(arg5, arg5)
        ctf_string(arg6, arg6)
        ctf_integer(unsigned short, arg7, arg7)
    )
)



TRACEPOINT_EVENT(CLOG_PACKET_C, LogPacketLongHeaderInitial,
    TP_ARGS(
        unsigned char, arg2,
        unsigned char, arg3,
        unsigned long long, arg4,
        unsigned int, arg5,
        const char *, arg6,
        const char *, arg7,
        unsigned short, arg8,
        unsigned short, arg9),
    TP_FIELDS(
        ctf_integer(unsigned char, arg2, arg2)
        ctf_integer(unsigned char, arg3, arg3)
        ctf_integer(uint64_t, arg4, arg4)
        ctf_integer(unsigned int, arg5, arg5)
        ctf_string(arg6, arg6)
        ctf_string(arg7, arg7)
        ctf_integer(unsigned short, arg8, arg8)
        ctf_integer(unsigned short, arg9, arg9)
    )
)



TRACEPOINT_EVENT(CLOG_PACKET_C, LogPacketLongHeader,
    TP_ARGS(
        unsigned char, arg2,
        unsigned char, arg3,
        unsigned long long, arg4,
        unsigned int, arg5,
        const char *, arg6,
        const char *, arg7,
        const char *, arg8,
        unsigned short, arg9),
    TP_FIELDS(
        ctf_integer(unsigned char, arg2, arg2)
        ctf_integer(unsigned char, arg3, arg3)
        ctf_integer(uint64_t, arg4, arg4)
        ctf_integer(unsigned int, arg5, arg5)
        ctf_string(arg6, arg6)
        ctf_string(arg7, arg7)
        ctf_string(arg8, arg8)
        ctf_integer(unsigned short, arg9, arg9)
    )
)



TRACEPOINT_EVENT(CLOG_PACKET_C, LogPacketLongHeaderUnsupported,
    TP_ARGS(
        unsigned char, arg2,
        unsigned char, arg3,
        unsigned long long, arg4,
        unsigned int, arg5,
        const char *, arg6,
        const char *, arg7),
    TP_FIELDS(
        ctf_integer(unsigned char, arg2, arg2)
        ctf_integer(unsigned char, arg3, arg3)
        ctf_integer(uint64_t, arg4, arg4)
        ctf_integer(unsigned int, arg5, arg5)
        ctf_string(arg6, arg6)
        ctf_string(arg7, arg7)
    )
)



TRACEPOINT_EVENT(CLOG_PACKET_C, LogPacketShortHeader,
    TP_ARGS(
        unsigned char, arg2,
        unsigned char, arg3,
        unsigned long long, arg4,
        const char *, arg5,
        unsigned short, arg6,
        unsigned short, arg7,
        unsigned short, arg8),
    TP_FIELDS(
        ctf_integer(unsigned char, arg2, arg2)
        ctf_integer(unsigned char, arg3, arg3)
        ctf_integer(uint64_t, arg4, arg4)
        ctf_string(arg5, arg5)
        ctf_integer(unsigned short, arg6, arg6)
        ctf_integer(unsigned short, arg7, arg7)
        ctf_integer(unsigned short, arg8, arg8)
    )
)



TRACEPOINT_EVENT(CLOG_PACKET_C, AllocFailure,
    TP_ARGS(
        const char *, arg2,
        unsigned long long, arg3),
    TP_FIELDS(
        ctf_string(arg2, arg2)
        ctf_integer(uint64_t, arg3, arg3)
    )
)



TRACEPOINT_EVENT(CLOG_PACKET_C, ConnDropPacket,
    TP_ARGS(
        const void *, arg2,
        unsigned int, arg3_len,
        const void *, arg3,
        unsigned int, arg4_len,
        const void *, arg4,
        const char *, arg5),
    TP_FIELDS(
        ctf_integer_hex(uint64_t, arg2, (uint64_t)arg2)
        ctf_integer(unsigned int, arg3_len, arg3_len)
        ctf_sequence(char, arg3, arg3, unsigned int, arg3_len)
        ctf_integer(unsigned int, arg4_len, arg4_len)
        ctf_sequence(char, arg4, arg4, unsigned int, arg4_len)
        ctf_string(arg5, arg5)
    )
)



TRACEPOINT_EVENT(CLOG_PACKET_C, BindingDropPacket,
    TP_ARGS(
        const void *, arg2,
        unsigned int, arg3_len,
        const void *, arg3,
        unsigned int, arg4_len,
        const void *, arg4,
        const char *, arg5),
    TP_FIELDS(
        ctf_integer_hex(uint64_t, arg2, (uint64_t)arg2)
        ctf_integer(unsigned int, arg3_len, arg3_len)
        ctf_sequence(char, arg3, arg3, unsigned int, arg3_len)
        ctf_integer(unsigned int, arg4_len, arg4_len)
        ctf_sequence(char, arg4, arg4, unsigned int, arg4_len)
        ctf_string(arg5, arg5)
    )
)



TRACEPOINT_EVENT(CLOG_PACKET_C, ConnDropPacketEx,
    TP_ARGS(
        const void *, arg2,
        unsigned long long, arg3,
        unsigned int, arg4_len,
        const void *, arg4,
        unsigned int, arg5_len,
        const void *, arg5,
        const char *, arg6),
    TP_FIELDS(
        ctf_integer_hex(uint64_t, arg2, (uint64_t)arg2)
        ctf_integer(uint64_t, arg3, arg3)
        ctf_integer(unsigned int, arg4_len, arg4_len)
        ctf_sequence(char, arg4, arg4, unsigned int, arg4_len)
        ctf_integer(unsigned int, arg5_len, arg5_len)
        ctf_sequence(char, arg5, arg5, unsigned int, arg5_len)
        ctf_string(arg6, arg6)
    )
)



TRACEPOINT_EVENT(CLOG_PACKET_C, BindingDropPacketEx,
    TP_ARGS(
        const void *, arg2,
        unsigned long long, arg3,
        unsigned int, arg4_len,
        const void *, arg4,
        unsigned int, arg5_len,
        const void *, arg5,
        const char *, arg6),
    TP_FIELDS(
        ctf_integer_hex(uint64_t, arg2, (uint64_t)arg2)
        ctf_integer(uint64_t, arg3, arg3)
        ctf_integer(unsigned int, arg4_len, arg4_len)
        ctf_sequence(char, arg4, arg4, unsigned int, arg4_len)
        ctf_integer(unsigned int, arg5_len, arg5_len)
        ctf_sequence(char, arg5, arg5, unsigned int, arg5_len)
        ctf_string(arg6, arg6)
    )
)

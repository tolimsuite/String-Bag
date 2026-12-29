


TRACEPOINT_EVENT(CLOG_TICKETTEST_CPP, ClientResumptionTicketDecodeFailTpLengthShort,
    TP_ARGS(
        unsigned int, arg2,
        unsigned int, arg3),
    TP_FIELDS(
        ctf_integer(unsigned int, arg2, arg2)
        ctf_integer(unsigned int, arg3, arg3)
    )
)



TRACEPOINT_EVENT(CLOG_TICKETTEST_CPP, ClientResumptionTicketDecodeFailTpLengthEncodedWrong,
    TP_ARGS(
        unsigned int, arg2,
        unsigned int, arg3),
    TP_FIELDS(
        ctf_integer(unsigned int, arg2, arg2)
        ctf_integer(unsigned int, arg3, arg3)
    )
)



TRACEPOINT_EVENT(CLOG_TICKETTEST_CPP, ClientResumptionTicketDecodeFailTicketLengthShort,
    TP_ARGS(
        unsigned int, arg2,
        unsigned int, arg3),
    TP_FIELDS(
        ctf_integer(unsigned int, arg2, arg2)
        ctf_integer(unsigned int, arg3, arg3)
    )
)



TRACEPOINT_EVENT(CLOG_TICKETTEST_CPP, ClientResumptionTicketDecodeFailTicketLengthEncodedWrong,
    TP_ARGS(
        unsigned int, arg2,
        unsigned int, arg3),
    TP_FIELDS(
        ctf_integer(unsigned int, arg2, arg2)
        ctf_integer(unsigned int, arg3, arg3)
    )
)



TRACEPOINT_EVENT(CLOG_TICKETTEST_CPP, ServerResumptionTicketDecodeFailAlpnLengthShort,
    TP_ARGS(
        unsigned int, arg2,
        unsigned int, arg3),
    TP_FIELDS(
        ctf_integer(unsigned int, arg2, arg2)
        ctf_integer(unsigned int, arg3, arg3)
    )
)



TRACEPOINT_EVENT(CLOG_TICKETTEST_CPP, ServerResumptionTicketDecodeFailAlpnLengthEncodedWrong,
    TP_ARGS(
        unsigned int, arg2,
        unsigned int, arg3),
    TP_FIELDS(
        ctf_integer(unsigned int, arg2, arg2)
        ctf_integer(unsigned int, arg3, arg3)
    )
)



TRACEPOINT_EVENT(CLOG_TICKETTEST_CPP, ServerResumptionTicketDecodeFailTpLengthShort,
    TP_ARGS(
        unsigned int, arg2,
        unsigned int, arg3),
    TP_FIELDS(
        ctf_integer(unsigned int, arg2, arg2)
        ctf_integer(unsigned int, arg3, arg3)
    )
)



TRACEPOINT_EVENT(CLOG_TICKETTEST_CPP, ServerResumptionTicketDecodeFailTpLengthEncodedWrong,
    TP_ARGS(
        unsigned int, arg2,
        unsigned int, arg3),
    TP_FIELDS(
        ctf_integer(unsigned int, arg2, arg2)
        ctf_integer(unsigned int, arg3, arg3)
    )
)



TRACEPOINT_EVENT(CLOG_TICKETTEST_CPP, ServerResumptionTicketDecodeFailAppDataLengthShort,
    TP_ARGS(
        unsigned int, arg2,
        unsigned int, arg3),
    TP_FIELDS(
        ctf_integer(unsigned int, arg2, arg2)
        ctf_integer(unsigned int, arg3, arg3)
    )
)



TRACEPOINT_EVENT(CLOG_TICKETTEST_CPP, ServerResumptionTicketDecodeFailAppDataLengthEncodedWrong,
    TP_ARGS(
        unsigned int, arg2,
        unsigned int, arg3),
    TP_FIELDS(
        ctf_integer(unsigned int, arg2, arg2)
        ctf_integer(unsigned int, arg3, arg3)
    )
)

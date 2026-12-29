#ifndef CLOG_DO_NOT_INCLUDE_HEADER
#include <clog.h>
#endif
#undef TRACEPOINT_PROVIDER
#define TRACEPOINT_PROVIDER CLOG_STREAM_RECV_C
#undef TRACEPOINT_PROBE_DYNAMIC_LINKAGE
#define  TRACEPOINT_PROBE_DYNAMIC_LINKAGE
#undef TRACEPOINT_INCLUDE
#define TRACEPOINT_INCLUDE "stream_recv.c.clog.h.lttng.h"
#if !defined(DEF_CLOG_STREAM_RECV_C) || defined(TRACEPOINT_HEADER_MULTI_READ)
#define DEF_CLOG_STREAM_RECV_C
#include <lttng/tracepoint.h>
#define __int64 __int64_t
#include "stream_recv.c.clog.h.lttng.h"
#endif
#include <lttng/tracepoint-event.h>
#ifndef _clog_MACRO_QuicTraceLogStreamWarning
#define _clog_MACRO_QuicTraceLogStreamWarning  1
#define QuicTraceLogStreamWarning(a, ...) _clog_CAT(_clog_ARGN_SELECTOR(__VA_ARGS__), _clog_CAT(_,a(#a, __VA_ARGS__)))
#endif
#ifndef _clog_MACRO_QuicTraceLogStreamInfo
#define _clog_MACRO_QuicTraceLogStreamInfo  1
#define QuicTraceLogStreamInfo(a, ...) _clog_CAT(_clog_ARGN_SELECTOR(__VA_ARGS__), _clog_CAT(_,a(#a, __VA_ARGS__)))
#endif
#ifndef _clog_MACRO_QuicTraceLogStreamVerbose
#define _clog_MACRO_QuicTraceLogStreamVerbose  1
#define QuicTraceLogStreamVerbose(a, ...) _clog_CAT(_clog_ARGN_SELECTOR(__VA_ARGS__), _clog_CAT(_,a(#a, __VA_ARGS__)))
#endif
#ifndef _clog_MACRO_QuicTraceEvent
#define _clog_MACRO_QuicTraceEvent  1
#define QuicTraceEvent(a, ...) _clog_CAT(_clog_ARGN_SELECTOR(__VA_ARGS__), _clog_CAT(_,a(#a, __VA_ARGS__)))
#endif
#ifdef __cplusplus
extern "C" {
#endif
#ifndef _clog_3_ARGS_TRACE_ReliableResetNotNegotiatedError
#define _clog_3_ARGS_TRACE_ReliableResetNotNegotiatedError(uniqueId, arg1, encoded_arg_string)\
tracepoint(CLOG_STREAM_RECV_C, ReliableResetNotNegotiatedError , arg1);\

#endif




#ifndef _clog_3_ARGS_TRACE_ResetEarly
#define _clog_3_ARGS_TRACE_ResetEarly(uniqueId, arg1, encoded_arg_string)\
tracepoint(CLOG_STREAM_RECV_C, ResetEarly , arg1);\

#endif




#ifndef _clog_3_ARGS_TRACE_ResetTooBig
#define _clog_3_ARGS_TRACE_ResetTooBig(uniqueId, arg1, encoded_arg_string)\
tracepoint(CLOG_STREAM_RECV_C, ResetTooBig , arg1);\

#endif




#ifndef _clog_3_ARGS_TRACE_ReceiveTooBig
#define _clog_3_ARGS_TRACE_ReceiveTooBig(uniqueId, arg1, encoded_arg_string)\
tracepoint(CLOG_STREAM_RECV_C, ReceiveTooBig , arg1);\

#endif




#ifndef _clog_3_ARGS_TRACE_ReceiveBeyondFlowControl
#define _clog_3_ARGS_TRACE_ReceiveBeyondFlowControl(uniqueId, arg1, encoded_arg_string)\
tracepoint(CLOG_STREAM_RECV_C, ReceiveBeyondFlowControl , arg1);\

#endif




#ifndef _clog_3_ARGS_TRACE_RemoteCloseReset
#define _clog_3_ARGS_TRACE_RemoteCloseReset(uniqueId, arg1, encoded_arg_string)\
tracepoint(CLOG_STREAM_RECV_C, RemoteCloseReset , arg1);\

#endif




#ifndef _clog_4_ARGS_TRACE_ReliableRecvOffsetSet
#define _clog_4_ARGS_TRACE_ReliableRecvOffsetSet(uniqueId, arg1, encoded_arg_string, arg3)\
tracepoint(CLOG_STREAM_RECV_C, ReliableRecvOffsetSet , arg1, arg3);\

#endif




#ifndef _clog_3_ARGS_TRACE_LocalCloseStopSending
#define _clog_3_ARGS_TRACE_LocalCloseStopSending(uniqueId, arg1, encoded_arg_string)\
tracepoint(CLOG_STREAM_RECV_C, LocalCloseStopSending , arg1);\

#endif




#ifndef _clog_3_ARGS_TRACE_TreatFinAsReset
#define _clog_3_ARGS_TRACE_TreatFinAsReset(uniqueId, arg1, encoded_arg_string)\
tracepoint(CLOG_STREAM_RECV_C, TreatFinAsReset , arg1);\

#endif




#ifndef _clog_3_ARGS_TRACE_QueueRecvFlush
#define _clog_3_ARGS_TRACE_QueueRecvFlush(uniqueId, arg1, encoded_arg_string)\
tracepoint(CLOG_STREAM_RECV_C, QueueRecvFlush , arg1);\

#endif




#ifndef _clog_4_ARGS_TRACE_IndicatePeerSendAbort
#define _clog_4_ARGS_TRACE_IndicatePeerSendAbort(uniqueId, arg1, encoded_arg_string, arg3)\
tracepoint(CLOG_STREAM_RECV_C, IndicatePeerSendAbort , arg1, arg3);\

#endif




#ifndef _clog_4_ARGS_TRACE_IndicatePeerReceiveAborted
#define _clog_4_ARGS_TRACE_IndicatePeerReceiveAborted(uniqueId, arg1, encoded_arg_string, arg3)\
tracepoint(CLOG_STREAM_RECV_C, IndicatePeerReceiveAborted , arg1, arg3);\

#endif




#ifndef _clog_3_ARGS_TRACE_IgnoreRecvAfterClose
#define _clog_3_ARGS_TRACE_IgnoreRecvAfterClose(uniqueId, arg1, encoded_arg_string)\
tracepoint(CLOG_STREAM_RECV_C, IgnoreRecvAfterClose , arg1);\

#endif




#ifndef _clog_3_ARGS_TRACE_IgnoreRecvAfterAbort
#define _clog_3_ARGS_TRACE_IgnoreRecvAfterAbort(uniqueId, arg1, encoded_arg_string)\
tracepoint(CLOG_STREAM_RECV_C, IgnoreRecvAfterAbort , arg1);\

#endif




#ifndef _clog_3_ARGS_TRACE_FlowControlExhausted
#define _clog_3_ARGS_TRACE_FlowControlExhausted(uniqueId, arg1, encoded_arg_string)\
tracepoint(CLOG_STREAM_RECV_C, FlowControlExhausted , arg1);\

#endif




#ifndef _clog_6_ARGS_TRACE_Receive
#define _clog_6_ARGS_TRACE_Receive(uniqueId, arg1, encoded_arg_string, arg3, arg4, arg5)\
tracepoint(CLOG_STREAM_RECV_C, Receive , arg1, arg3, arg4, arg5);\

#endif




#ifndef _clog_4_ARGS_TRACE_RemoteBlocked
#define _clog_4_ARGS_TRACE_RemoteBlocked(uniqueId, arg1, encoded_arg_string, arg3)\
tracepoint(CLOG_STREAM_RECV_C, RemoteBlocked , arg1, arg3);\

#endif




#ifndef _clog_7_ARGS_TRACE_IncreaseRxBuffer
#define _clog_7_ARGS_TRACE_IncreaseRxBuffer(uniqueId, arg1, encoded_arg_string, arg3, arg4, arg5, arg6)\
tracepoint(CLOG_STREAM_RECV_C, IncreaseRxBuffer , arg1, arg3, arg4, arg5, arg6);\

#endif




#ifndef _clog_3_ARGS_TRACE_UpdateFlowControl
#define _clog_3_ARGS_TRACE_UpdateFlowControl(uniqueId, arg1, encoded_arg_string)\
tracepoint(CLOG_STREAM_RECV_C, UpdateFlowControl , arg1);\

#endif




#ifndef _clog_3_ARGS_TRACE_IgnoreRecvFlush
#define _clog_3_ARGS_TRACE_IgnoreRecvFlush(uniqueId, arg1, encoded_arg_string)\
tracepoint(CLOG_STREAM_RECV_C, IgnoreRecvFlush , arg1);\

#endif




#ifndef _clog_3_ARGS_TRACE_IndicatePeerSendShutdown
#define _clog_3_ARGS_TRACE_IndicatePeerSendShutdown(uniqueId, arg1, encoded_arg_string)\
tracepoint(CLOG_STREAM_RECV_C, IndicatePeerSendShutdown , arg1);\

#endif




#ifndef _clog_4_ARGS_TRACE_StreamRecvState
#define _clog_4_ARGS_TRACE_StreamRecvState(uniqueId, encoded_arg_string, arg2, arg3)\
tracepoint(CLOG_STREAM_RECV_C, StreamRecvState , arg2, arg3);\

#endif




#ifndef _clog_4_ARGS_TRACE_AllocFailure
#define _clog_4_ARGS_TRACE_AllocFailure(uniqueId, encoded_arg_string, arg2, arg3)\
tracepoint(CLOG_STREAM_RECV_C, AllocFailure , arg2, arg3);\

#endif




#ifndef _clog_4_ARGS_TRACE_StreamError
#define _clog_4_ARGS_TRACE_StreamError(uniqueId, encoded_arg_string, arg2, arg3)\
tracepoint(CLOG_STREAM_RECV_C, StreamError , arg2, arg3);\

#endif




#ifndef _clog_4_ARGS_TRACE_StreamReceiveFrame
#define _clog_4_ARGS_TRACE_StreamReceiveFrame(uniqueId, encoded_arg_string, arg2, arg3)\
tracepoint(CLOG_STREAM_RECV_C, StreamReceiveFrame , arg2, arg3);\

#endif




#ifndef _clog_3_ARGS_TRACE_StreamReceiveFrameComplete
#define _clog_3_ARGS_TRACE_StreamReceiveFrameComplete(uniqueId, encoded_arg_string, arg2)\
tracepoint(CLOG_STREAM_RECV_C, StreamReceiveFrameComplete , arg2);\

#endif




#ifndef _clog_6_ARGS_TRACE_StreamAppReceive
#define _clog_6_ARGS_TRACE_StreamAppReceive(uniqueId, encoded_arg_string, arg2, arg3, arg4, arg5)\
tracepoint(CLOG_STREAM_RECV_C, StreamAppReceive , arg2, arg3, arg4, arg5);\

#endif




#ifndef _clog_4_ARGS_TRACE_StreamAppReceiveComplete
#define _clog_4_ARGS_TRACE_StreamAppReceiveComplete(uniqueId, encoded_arg_string, arg2, arg3)\
tracepoint(CLOG_STREAM_RECV_C, StreamAppReceiveComplete , arg2, arg3);\

#endif




#ifdef __cplusplus
}
#endif
#ifdef CLOG_INLINE_IMPLEMENTATION
#include "quic.clog_stream_recv.c.clog.h.c"
#endif

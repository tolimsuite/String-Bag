#ifndef CLOG_DO_NOT_INCLUDE_HEADER
#include <clog.h>
#endif
#undef TRACEPOINT_PROVIDER
#define TRACEPOINT_PROVIDER CLOG_STREAM_SEND_C
#undef TRACEPOINT_PROBE_DYNAMIC_LINKAGE
#define  TRACEPOINT_PROBE_DYNAMIC_LINKAGE
#undef TRACEPOINT_INCLUDE
#define TRACEPOINT_INCLUDE "stream_send.c.clog.h.lttng.h"
#if !defined(DEF_CLOG_STREAM_SEND_C) || defined(TRACEPOINT_HEADER_MULTI_READ)
#define DEF_CLOG_STREAM_SEND_C
#include <lttng/tracepoint.h>
#define __int64 __int64_t
#include "stream_send.c.clog.h.lttng.h"
#endif
#include <lttng/tracepoint-event.h>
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
#ifndef _clog_3_ARGS_TRACE_IndicateSendShutdownComplete
#define _clog_3_ARGS_TRACE_IndicateSendShutdownComplete(uniqueId, arg1, encoded_arg_string)\
tracepoint(CLOG_STREAM_SEND_C, IndicateSendShutdownComplete , arg1);\

#endif




#ifndef _clog_4_ARGS_TRACE_IndicateSendCanceled
#define _clog_4_ARGS_TRACE_IndicateSendCanceled(uniqueId, arg1, encoded_arg_string, arg3)\
tracepoint(CLOG_STREAM_SEND_C, IndicateSendCanceled , arg1, arg3);\

#endif




#ifndef _clog_4_ARGS_TRACE_IndicateSendComplete
#define _clog_4_ARGS_TRACE_IndicateSendComplete(uniqueId, arg1, encoded_arg_string, arg3)\
tracepoint(CLOG_STREAM_SEND_C, IndicateSendComplete , arg1, arg3);\

#endif




#ifndef _clog_7_ARGS_TRACE_SendQueued
#define _clog_7_ARGS_TRACE_SendQueued(uniqueId, arg1, encoded_arg_string, arg3, arg4, arg5, arg6)\
tracepoint(CLOG_STREAM_SEND_C, SendQueued , arg1, arg3, arg4, arg5, arg6);\

#endif




#ifndef _clog_3_ARGS_TRACE_NoMoreRoom
#define _clog_3_ARGS_TRACE_NoMoreRoom(uniqueId, arg1, encoded_arg_string)\
tracepoint(CLOG_STREAM_SEND_C, NoMoreRoom , arg1);\

#endif




#ifndef _clog_3_ARGS_TRACE_NoMoreFrames
#define _clog_3_ARGS_TRACE_NoMoreFrames(uniqueId, arg1, encoded_arg_string)\
tracepoint(CLOG_STREAM_SEND_C, NoMoreFrames , arg1);\

#endif




#ifndef _clog_6_ARGS_TRACE_AddFrame
#define _clog_6_ARGS_TRACE_AddFrame(uniqueId, arg1, encoded_arg_string, arg3, arg4, arg5)\
tracepoint(CLOG_STREAM_SEND_C, AddFrame , arg1, arg3, arg4, arg5);\

#endif




#ifndef _clog_3_ARGS_TRACE_RecoverOpen
#define _clog_3_ARGS_TRACE_RecoverOpen(uniqueId, arg1, encoded_arg_string)\
tracepoint(CLOG_STREAM_SEND_C, RecoverOpen , arg1);\

#endif




#ifndef _clog_3_ARGS_TRACE_RecoverFin
#define _clog_3_ARGS_TRACE_RecoverFin(uniqueId, arg1, encoded_arg_string)\
tracepoint(CLOG_STREAM_SEND_C, RecoverFin , arg1);\

#endif




#ifndef _clog_5_ARGS_TRACE_RecoverRange
#define _clog_5_ARGS_TRACE_RecoverRange(uniqueId, arg1, encoded_arg_string, arg3, arg4)\
tracepoint(CLOG_STREAM_SEND_C, RecoverRange , arg1, arg3, arg4);\

#endif




#ifndef _clog_6_ARGS_TRACE_AckRangeMsg
#define _clog_6_ARGS_TRACE_AckRangeMsg(uniqueId, arg1, encoded_arg_string, arg3, arg4, arg5)\
tracepoint(CLOG_STREAM_SEND_C, AckRangeMsg , arg1, arg3, arg4, arg5);\

#endif




#ifndef _clog_4_ARGS_TRACE_Send0RttUpdated
#define _clog_4_ARGS_TRACE_Send0RttUpdated(uniqueId, arg1, encoded_arg_string, arg3)\
tracepoint(CLOG_STREAM_SEND_C, Send0RttUpdated , arg1, arg3);\

#endif




#ifndef _clog_3_ARGS_TRACE_SendQueueDrained
#define _clog_3_ARGS_TRACE_SendQueueDrained(uniqueId, arg1, encoded_arg_string)\
tracepoint(CLOG_STREAM_SEND_C, SendQueueDrained , arg1);\

#endif




#ifndef _clog_12_ARGS_TRACE_SendDump
#define _clog_12_ARGS_TRACE_SendDump(uniqueId, arg1, encoded_arg_string, arg3, arg4, arg5, arg6, arg7, arg8, arg9, arg10, arg11)\
tracepoint(CLOG_STREAM_SEND_C, SendDump , arg1, arg3, arg4, arg5, arg6, arg7, arg8, arg9, arg10, arg11);\

#endif




#ifndef _clog_5_ARGS_TRACE_SendDumpAck
#define _clog_5_ARGS_TRACE_SendDumpAck(uniqueId, arg1, encoded_arg_string, arg3, arg4)\
tracepoint(CLOG_STREAM_SEND_C, SendDumpAck , arg1, arg3, arg4);\

#endif




#ifndef _clog_4_ARGS_TRACE_StreamSendState
#define _clog_4_ARGS_TRACE_StreamSendState(uniqueId, encoded_arg_string, arg2, arg3)\
tracepoint(CLOG_STREAM_SEND_C, StreamSendState , arg2, arg3);\

#endif




#ifndef _clog_4_ARGS_TRACE_StreamWriteFrames
#define _clog_4_ARGS_TRACE_StreamWriteFrames(uniqueId, encoded_arg_string, arg2, arg3)\
tracepoint(CLOG_STREAM_SEND_C, StreamWriteFrames , arg2, arg3);\

#endif




#ifdef __cplusplus
}
#endif
#ifdef CLOG_INLINE_IMPLEMENTATION
#include "quic.clog_stream_send.c.clog.h.c"
#endif

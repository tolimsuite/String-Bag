#ifndef CLOG_DO_NOT_INCLUDE_HEADER
#include <clog.h>
#endif
#undef TRACEPOINT_PROVIDER
#define TRACEPOINT_PROVIDER CLOG_STREAM_C
#undef TRACEPOINT_PROBE_DYNAMIC_LINKAGE
#define  TRACEPOINT_PROBE_DYNAMIC_LINKAGE
#undef TRACEPOINT_INCLUDE
#define TRACEPOINT_INCLUDE "stream.c.clog.h.lttng.h"
#if !defined(DEF_CLOG_STREAM_C) || defined(TRACEPOINT_HEADER_MULTI_READ)
#define DEF_CLOG_STREAM_C
#include <lttng/tracepoint.h>
#define __int64 __int64_t
#include "stream.c.clog.h.lttng.h"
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
#ifndef _clog_3_ARGS_TRACE_CloseWithoutShutdown
#define _clog_3_ARGS_TRACE_CloseWithoutShutdown(uniqueId, arg1, encoded_arg_string)\
tracepoint(CLOG_STREAM_C, CloseWithoutShutdown , arg1);\

#endif




#ifndef _clog_3_ARGS_TRACE_EventSilentDiscard
#define _clog_3_ARGS_TRACE_EventSilentDiscard(uniqueId, arg1, encoded_arg_string)\
tracepoint(CLOG_STREAM_C, EventSilentDiscard , arg1);\

#endif




#ifndef _clog_3_ARGS_TRACE_ShutdownImmediatePendingReliableReset
#define _clog_3_ARGS_TRACE_ShutdownImmediatePendingReliableReset(uniqueId, arg1, encoded_arg_string)\
tracepoint(CLOG_STREAM_C, ShutdownImmediatePendingReliableReset , arg1);\

#endif




#ifndef _clog_4_ARGS_TRACE_UpdatePriority
#define _clog_4_ARGS_TRACE_UpdatePriority(uniqueId, arg1, encoded_arg_string, arg3)\
tracepoint(CLOG_STREAM_C, UpdatePriority , arg1, arg3);\

#endif




#ifndef _clog_3_ARGS_TRACE_MultipleReliableResetSendNotSupported
#define _clog_3_ARGS_TRACE_MultipleReliableResetSendNotSupported(uniqueId, arg1, encoded_arg_string)\
tracepoint(CLOG_STREAM_C, MultipleReliableResetSendNotSupported , arg1);\

#endif




#ifndef _clog_4_ARGS_TRACE_ReliableSendOffsetSet
#define _clog_4_ARGS_TRACE_ReliableSendOffsetSet(uniqueId, arg1, encoded_arg_string, arg3)\
tracepoint(CLOG_STREAM_C, ReliableSendOffsetSet , arg1, arg3);\

#endif




#ifndef _clog_3_ARGS_TRACE_ConfiguredForDelayedIDFC
#define _clog_3_ARGS_TRACE_ConfiguredForDelayedIDFC(uniqueId, arg1, encoded_arg_string)\
tracepoint(CLOG_STREAM_C, ConfiguredForDelayedIDFC , arg1);\

#endif




#ifndef _clog_6_ARGS_TRACE_IndicateStartComplete
#define _clog_6_ARGS_TRACE_IndicateStartComplete(uniqueId, arg1, encoded_arg_string, arg3, arg4, arg5)\
tracepoint(CLOG_STREAM_C, IndicateStartComplete , arg1, arg3, arg4, arg5);\

#endif




#ifndef _clog_8_ARGS_TRACE_IndicateStreamShutdownComplete
#define _clog_8_ARGS_TRACE_IndicateStreamShutdownComplete(uniqueId, arg1, encoded_arg_string, arg3, arg4, arg5, arg6, arg7)\
tracepoint(CLOG_STREAM_C, IndicateStreamShutdownComplete , arg1, arg3, arg4, arg5, arg6, arg7);\

#endif




#ifndef _clog_4_ARGS_TRACE_StreamNotifyInsufficientRecvBuffer
#define _clog_4_ARGS_TRACE_StreamNotifyInsufficientRecvBuffer(uniqueId, arg1, encoded_arg_string, arg3)\
tracepoint(CLOG_STREAM_C, StreamNotifyInsufficientRecvBuffer , arg1, arg3);\

#endif




#ifndef _clog_4_ARGS_TRACE_StreamAlloc
#define _clog_4_ARGS_TRACE_StreamAlloc(uniqueId, encoded_arg_string, arg2, arg3)\
tracepoint(CLOG_STREAM_C, StreamAlloc , arg2, arg3);\

#endif




#ifndef _clog_3_ARGS_TRACE_StreamDestroyed
#define _clog_3_ARGS_TRACE_StreamDestroyed(uniqueId, encoded_arg_string, arg2)\
tracepoint(CLOG_STREAM_C, StreamDestroyed , arg2);\

#endif




#ifndef _clog_6_ARGS_TRACE_StreamCreated
#define _clog_6_ARGS_TRACE_StreamCreated(uniqueId, encoded_arg_string, arg2, arg3, arg4, arg5)\
tracepoint(CLOG_STREAM_C, StreamCreated , arg2, arg3, arg4, arg5);\

#endif




#ifndef _clog_4_ARGS_TRACE_StreamSendState
#define _clog_4_ARGS_TRACE_StreamSendState(uniqueId, encoded_arg_string, arg2, arg3)\
tracepoint(CLOG_STREAM_C, StreamSendState , arg2, arg3);\

#endif




#ifndef _clog_4_ARGS_TRACE_StreamRecvState
#define _clog_4_ARGS_TRACE_StreamRecvState(uniqueId, encoded_arg_string, arg2, arg3)\
tracepoint(CLOG_STREAM_C, StreamRecvState , arg2, arg3);\

#endif




#ifndef _clog_6_ARGS_TRACE_StreamRundown
#define _clog_6_ARGS_TRACE_StreamRundown(uniqueId, encoded_arg_string, arg2, arg3, arg4, arg5)\
tracepoint(CLOG_STREAM_C, StreamRundown , arg2, arg3, arg4, arg5);\

#endif




#ifndef _clog_4_ARGS_TRACE_StreamOutFlowBlocked
#define _clog_4_ARGS_TRACE_StreamOutFlowBlocked(uniqueId, encoded_arg_string, arg2, arg3)\
tracepoint(CLOG_STREAM_C, StreamOutFlowBlocked , arg2, arg3);\

#endif




#ifdef __cplusplus
}
#endif
#ifdef CLOG_INLINE_IMPLEMENTATION
#include "quic.clog_stream.c.clog.h.c"
#endif

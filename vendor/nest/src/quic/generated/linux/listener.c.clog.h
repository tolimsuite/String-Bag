#ifndef CLOG_DO_NOT_INCLUDE_HEADER
#include <clog.h>
#endif
#undef TRACEPOINT_PROVIDER
#define TRACEPOINT_PROVIDER CLOG_LISTENER_C
#undef TRACEPOINT_PROBE_DYNAMIC_LINKAGE
#define  TRACEPOINT_PROBE_DYNAMIC_LINKAGE
#undef TRACEPOINT_INCLUDE
#define TRACEPOINT_INCLUDE "listener.c.clog.h.lttng.h"
#if !defined(DEF_CLOG_LISTENER_C) || defined(TRACEPOINT_HEADER_MULTI_READ)
#define DEF_CLOG_LISTENER_C
#include <lttng/tracepoint.h>
#define __int64 __int64_t
#include "listener.c.clog.h.lttng.h"
#endif
#include <lttng/tracepoint-event.h>
#ifndef _clog_MACRO_QuicTraceLogVerbose
#define _clog_MACRO_QuicTraceLogVerbose  1
#define QuicTraceLogVerbose(a, ...) _clog_CAT(_clog_ARGN_SELECTOR(__VA_ARGS__), _clog_CAT(_,a(#a, __VA_ARGS__)))
#endif
#ifndef _clog_MACRO_QuicTraceLogConnInfo
#define _clog_MACRO_QuicTraceLogConnInfo  1
#define QuicTraceLogConnInfo(a, ...) _clog_CAT(_clog_ARGN_SELECTOR(__VA_ARGS__), _clog_CAT(_,a(#a, __VA_ARGS__)))
#endif
#ifndef _clog_MACRO_QuicTraceEvent
#define _clog_MACRO_QuicTraceEvent  1
#define QuicTraceEvent(a, ...) _clog_CAT(_clog_ARGN_SELECTOR(__VA_ARGS__), _clog_CAT(_,a(#a, __VA_ARGS__)))
#endif
#ifdef __cplusplus
extern "C" {
#endif
#ifndef _clog_3_ARGS_TRACE_ListenerIndicateStopComplete
#define _clog_3_ARGS_TRACE_ListenerIndicateStopComplete(uniqueId, encoded_arg_string, arg2)\
tracepoint(CLOG_LISTENER_C, ListenerIndicateStopComplete , arg2);\

#endif




#ifndef _clog_4_ARGS_TRACE_ListenerIndicateNewConnection
#define _clog_4_ARGS_TRACE_ListenerIndicateNewConnection(uniqueId, encoded_arg_string, arg2, arg3)\
tracepoint(CLOG_LISTENER_C, ListenerIndicateNewConnection , arg2, arg3);\

#endif




#ifndef _clog_6_ARGS_TRACE_ListenerCibirIdSetInfo
#define _clog_6_ARGS_TRACE_ListenerCibirIdSetInfo(uniqueId, encoded_arg_string, arg2, arg3, arg4, arg5)\
tracepoint(CLOG_LISTENER_C, ListenerCibirIdSetInfo , arg2, arg3, arg4, arg5);\

#endif




#ifndef _clog_4_ARGS_TRACE_ListenerPartitionIndexSet
#define _clog_4_ARGS_TRACE_ListenerPartitionIndexSet(uniqueId, encoded_arg_string, arg2, arg3)\
tracepoint(CLOG_LISTENER_C, ListenerPartitionIndexSet , arg2, arg3);\

#endif




#ifndef _clog_6_ARGS_TRACE_CibirIdSetInfo
#define _clog_6_ARGS_TRACE_CibirIdSetInfo(uniqueId, arg1, encoded_arg_string, arg3, arg4, arg5)\
tracepoint(CLOG_LISTENER_C, CibirIdSetInfo , arg1, arg3, arg4, arg5);\

#endif




#ifndef _clog_4_ARGS_TRACE_ApiEnter
#define _clog_4_ARGS_TRACE_ApiEnter(uniqueId, encoded_arg_string, arg2, arg3)\
tracepoint(CLOG_LISTENER_C, ApiEnter , arg2, arg3);\

#endif




#ifndef _clog_4_ARGS_TRACE_AllocFailure
#define _clog_4_ARGS_TRACE_AllocFailure(uniqueId, encoded_arg_string, arg2, arg3)\
tracepoint(CLOG_LISTENER_C, AllocFailure , arg2, arg3);\

#endif




#ifndef _clog_4_ARGS_TRACE_ListenerCreated
#define _clog_4_ARGS_TRACE_ListenerCreated(uniqueId, encoded_arg_string, arg2, arg3)\
tracepoint(CLOG_LISTENER_C, ListenerCreated , arg2, arg3);\

#endif




#ifndef _clog_3_ARGS_TRACE_ApiExitStatus
#define _clog_3_ARGS_TRACE_ApiExitStatus(uniqueId, encoded_arg_string, arg2)\
tracepoint(CLOG_LISTENER_C, ApiExitStatus , arg2);\

#endif




#ifndef _clog_3_ARGS_TRACE_ListenerDestroyed
#define _clog_3_ARGS_TRACE_ListenerDestroyed(uniqueId, encoded_arg_string, arg2)\
tracepoint(CLOG_LISTENER_C, ListenerDestroyed , arg2);\

#endif




#ifndef _clog_2_ARGS_TRACE_ApiExit
#define _clog_2_ARGS_TRACE_ApiExit(uniqueId, encoded_arg_string)\
tracepoint(CLOG_LISTENER_C, ApiExit );\

#endif




#ifndef _clog_5_ARGS_TRACE_ListenerErrorStatus
#define _clog_5_ARGS_TRACE_ListenerErrorStatus(uniqueId, encoded_arg_string, arg2, arg3, arg4)\
tracepoint(CLOG_LISTENER_C, ListenerErrorStatus , arg2, arg3, arg4);\

#endif




#ifndef _clog_8_ARGS_TRACE_ListenerStarted
#define _clog_8_ARGS_TRACE_ListenerStarted(uniqueId, encoded_arg_string, arg2, arg3, arg4, arg4_len, arg5, arg5_len)\
tracepoint(CLOG_LISTENER_C, ListenerStarted , arg2, arg3, arg4_len, arg4, arg5_len, arg5);\

#endif




#ifndef _clog_3_ARGS_TRACE_ListenerStopped
#define _clog_3_ARGS_TRACE_ListenerStopped(uniqueId, encoded_arg_string, arg2)\
tracepoint(CLOG_LISTENER_C, ListenerStopped , arg2);\

#endif




#ifndef _clog_4_ARGS_TRACE_ListenerRundown
#define _clog_4_ARGS_TRACE_ListenerRundown(uniqueId, encoded_arg_string, arg2, arg3)\
tracepoint(CLOG_LISTENER_C, ListenerRundown , arg2, arg3);\

#endif




#ifndef _clog_4_ARGS_TRACE_ConnError
#define _clog_4_ARGS_TRACE_ConnError(uniqueId, encoded_arg_string, arg2, arg3)\
tracepoint(CLOG_LISTENER_C, ConnError , arg2, arg3);\

#endif




#ifdef __cplusplus
}
#endif
#ifdef CLOG_INLINE_IMPLEMENTATION
#include "quic.clog_listener.c.clog.h.c"
#endif

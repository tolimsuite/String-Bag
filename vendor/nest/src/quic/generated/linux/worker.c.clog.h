#ifndef CLOG_DO_NOT_INCLUDE_HEADER
#include <clog.h>
#endif
#undef TRACEPOINT_PROVIDER
#define TRACEPOINT_PROVIDER CLOG_WORKER_C
#undef TRACEPOINT_PROBE_DYNAMIC_LINKAGE
#define  TRACEPOINT_PROBE_DYNAMIC_LINKAGE
#undef TRACEPOINT_INCLUDE
#define TRACEPOINT_INCLUDE "worker.c.clog.h.lttng.h"
#if !defined(DEF_CLOG_WORKER_C) || defined(TRACEPOINT_HEADER_MULTI_READ)
#define DEF_CLOG_WORKER_C
#include <lttng/tracepoint.h>
#define __int64 __int64_t
#include "worker.c.clog.h.lttng.h"
#endif
#include <lttng/tracepoint-event.h>
#ifndef _clog_MACRO_QuicTraceLogConnVerbose
#define _clog_MACRO_QuicTraceLogConnVerbose  1
#define QuicTraceLogConnVerbose(a, ...) _clog_CAT(_clog_ARGN_SELECTOR(__VA_ARGS__), _clog_CAT(_,a(#a, __VA_ARGS__)))
#endif
#ifndef _clog_MACRO_QuicTraceEvent
#define _clog_MACRO_QuicTraceEvent  1
#define QuicTraceEvent(a, ...) _clog_CAT(_clog_ARGN_SELECTOR(__VA_ARGS__), _clog_CAT(_,a(#a, __VA_ARGS__)))
#endif
#ifdef __cplusplus
extern "C" {
#endif
#ifndef _clog_5_ARGS_TRACE_IndicateIdealProcChanged
#define _clog_5_ARGS_TRACE_IndicateIdealProcChanged(uniqueId, arg1, encoded_arg_string, arg3, arg4)\
tracepoint(CLOG_WORKER_C, IndicateIdealProcChanged , arg1, arg3, arg4);\

#endif




#ifndef _clog_3_ARGS_TRACE_AbandonOnLibShutdown
#define _clog_3_ARGS_TRACE_AbandonOnLibShutdown(uniqueId, arg1, encoded_arg_string)\
tracepoint(CLOG_WORKER_C, AbandonOnLibShutdown , arg1);\

#endif




#ifndef _clog_5_ARGS_TRACE_WorkerCreated
#define _clog_5_ARGS_TRACE_WorkerCreated(uniqueId, encoded_arg_string, arg2, arg3, arg4)\
tracepoint(CLOG_WORKER_C, WorkerCreated , arg2, arg3, arg4);\

#endif




#ifndef _clog_5_ARGS_TRACE_WorkerErrorStatus
#define _clog_5_ARGS_TRACE_WorkerErrorStatus(uniqueId, encoded_arg_string, arg2, arg3, arg4)\
tracepoint(CLOG_WORKER_C, WorkerErrorStatus , arg2, arg3, arg4);\

#endif




#ifndef _clog_3_ARGS_TRACE_WorkerCleanup
#define _clog_3_ARGS_TRACE_WorkerCleanup(uniqueId, encoded_arg_string, arg2)\
tracepoint(CLOG_WORKER_C, WorkerCleanup , arg2);\

#endif




#ifndef _clog_3_ARGS_TRACE_WorkerDestroyed
#define _clog_3_ARGS_TRACE_WorkerDestroyed(uniqueId, encoded_arg_string, arg2)\
tracepoint(CLOG_WORKER_C, WorkerDestroyed , arg2);\

#endif




#ifndef _clog_4_ARGS_TRACE_ConnAssignWorker
#define _clog_4_ARGS_TRACE_ConnAssignWorker(uniqueId, encoded_arg_string, arg2, arg3)\
tracepoint(CLOG_WORKER_C, ConnAssignWorker , arg2, arg3);\

#endif




#ifndef _clog_4_ARGS_TRACE_ConnScheduleState
#define _clog_4_ARGS_TRACE_ConnScheduleState(uniqueId, encoded_arg_string, arg2, arg3)\
tracepoint(CLOG_WORKER_C, ConnScheduleState , arg2, arg3);\

#endif




#ifndef _clog_4_ARGS_TRACE_WorkerQueueDelayUpdated
#define _clog_4_ARGS_TRACE_WorkerQueueDelayUpdated(uniqueId, encoded_arg_string, arg2, arg3)\
tracepoint(CLOG_WORKER_C, WorkerQueueDelayUpdated , arg2, arg3);\

#endif




#ifndef _clog_5_ARGS_TRACE_WorkerActivityStateUpdated
#define _clog_5_ARGS_TRACE_WorkerActivityStateUpdated(uniqueId, encoded_arg_string, arg2, arg3, arg4)\
tracepoint(CLOG_WORKER_C, WorkerActivityStateUpdated , arg2, arg3, arg4);\

#endif




#ifndef _clog_3_ARGS_TRACE_WorkerStart
#define _clog_3_ARGS_TRACE_WorkerStart(uniqueId, encoded_arg_string, arg2)\
tracepoint(CLOG_WORKER_C, WorkerStart , arg2);\

#endif




#ifndef _clog_3_ARGS_TRACE_WorkerStop
#define _clog_3_ARGS_TRACE_WorkerStop(uniqueId, encoded_arg_string, arg2)\
tracepoint(CLOG_WORKER_C, WorkerStop , arg2);\

#endif




#ifndef _clog_4_ARGS_TRACE_AllocFailure
#define _clog_4_ARGS_TRACE_AllocFailure(uniqueId, encoded_arg_string, arg2, arg3)\
tracepoint(CLOG_WORKER_C, AllocFailure , arg2, arg3);\

#endif




#ifdef __cplusplus
}
#endif
#ifdef CLOG_INLINE_IMPLEMENTATION
#include "quic.clog_worker.c.clog.h.c"
#endif

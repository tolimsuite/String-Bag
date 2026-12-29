#ifndef CLOG_DO_NOT_INCLUDE_HEADER
#include <clog.h>
#endif
#undef TRACEPOINT_PROVIDER
#define TRACEPOINT_PROVIDER CLOG_PATH_C
#undef TRACEPOINT_PROBE_DYNAMIC_LINKAGE
#define  TRACEPOINT_PROBE_DYNAMIC_LINKAGE
#undef TRACEPOINT_INCLUDE
#define TRACEPOINT_INCLUDE "path.c.clog.h.lttng.h"
#if !defined(DEF_CLOG_PATH_C) || defined(TRACEPOINT_HEADER_MULTI_READ)
#define DEF_CLOG_PATH_C
#include <lttng/tracepoint.h>
#define __int64 __int64_t
#include "path.c.clog.h.lttng.h"
#endif
#include <lttng/tracepoint-event.h>
#ifndef _clog_MACRO_QuicTraceLogConnWarning
#define _clog_MACRO_QuicTraceLogConnWarning  1
#define QuicTraceLogConnWarning(a, ...) _clog_CAT(_clog_ARGN_SELECTOR(__VA_ARGS__), _clog_CAT(_,a(#a, __VA_ARGS__)))
#endif
#ifndef _clog_MACRO_QuicTraceLogConnInfo
#define _clog_MACRO_QuicTraceLogConnInfo  1
#define QuicTraceLogConnInfo(a, ...) _clog_CAT(_clog_ARGN_SELECTOR(__VA_ARGS__), _clog_CAT(_,a(#a, __VA_ARGS__)))
#endif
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
#ifndef _clog_4_ARGS_TRACE_ActivePathCidAssignmentFailed
#define _clog_4_ARGS_TRACE_ActivePathCidAssignmentFailed(uniqueId, arg1, encoded_arg_string, arg3)\
tracepoint(CLOG_PATH_C, ActivePathCidAssignmentFailed , arg1, arg3);\

#endif




#ifndef _clog_3_ARGS_TRACE_NonActivePathCidRetired
#define _clog_3_ARGS_TRACE_NonActivePathCidRetired(uniqueId, arg1, encoded_arg_string)\
tracepoint(CLOG_PATH_C, NonActivePathCidRetired , arg1);\

#endif




#ifndef _clog_5_ARGS_TRACE_PathActiveFallback
#define _clog_5_ARGS_TRACE_PathActiveFallback(uniqueId, arg1, encoded_arg_string, arg3, arg4)\
tracepoint(CLOG_PATH_C, PathActiveFallback , arg1, arg3, arg4);\

#endif




#ifndef _clog_4_ARGS_TRACE_PathQeoEnabled
#define _clog_4_ARGS_TRACE_PathQeoEnabled(uniqueId, arg1, encoded_arg_string, arg3)\
tracepoint(CLOG_PATH_C, PathQeoEnabled , arg1, arg3);\

#endif




#ifndef _clog_4_ARGS_TRACE_PathQeoDisabled
#define _clog_4_ARGS_TRACE_PathQeoDisabled(uniqueId, arg1, encoded_arg_string, arg3)\
tracepoint(CLOG_PATH_C, PathQeoDisabled , arg1, arg3);\

#endif




#ifndef _clog_3_ARGS_TRACE_IndicatePeerAddrChanged
#define _clog_3_ARGS_TRACE_IndicatePeerAddrChanged(uniqueId, arg1, encoded_arg_string)\
tracepoint(CLOG_PATH_C, IndicatePeerAddrChanged , arg1);\

#endif




#ifndef _clog_4_ARGS_TRACE_ConnPathInitialized
#define _clog_4_ARGS_TRACE_ConnPathInitialized(uniqueId, encoded_arg_string, arg2, arg3)\
tracepoint(CLOG_PATH_C, ConnPathInitialized , arg2, arg3);\

#endif




#ifndef _clog_5_ARGS_TRACE_ConnRemoteAddrAdded
#define _clog_5_ARGS_TRACE_ConnRemoteAddrAdded(uniqueId, encoded_arg_string, arg2, arg3, arg3_len)\
tracepoint(CLOG_PATH_C, ConnRemoteAddrAdded , arg2, arg3_len, arg3);\

#endif




#ifndef _clog_4_ARGS_TRACE_ConnPathRemoved
#define _clog_4_ARGS_TRACE_ConnPathRemoved(uniqueId, encoded_arg_string, arg2, arg3)\
tracepoint(CLOG_PATH_C, ConnPathRemoved , arg2, arg3);\

#endif




#ifndef _clog_4_ARGS_TRACE_ConnError
#define _clog_4_ARGS_TRACE_ConnError(uniqueId, encoded_arg_string, arg2, arg3)\
tracepoint(CLOG_PATH_C, ConnError , arg2, arg3);\

#endif




#ifndef _clog_5_ARGS_TRACE_ConnPathValidated
#define _clog_5_ARGS_TRACE_ConnPathValidated(uniqueId, encoded_arg_string, arg2, arg3, arg4)\
tracepoint(CLOG_PATH_C, ConnPathValidated , arg2, arg3, arg4);\

#endif




#ifndef _clog_5_ARGS_TRACE_ConnPathActive
#define _clog_5_ARGS_TRACE_ConnPathActive(uniqueId, encoded_arg_string, arg2, arg3, arg4)\
tracepoint(CLOG_PATH_C, ConnPathActive , arg2, arg3, arg4);\

#endif




#ifdef __cplusplus
}
#endif
#ifdef CLOG_INLINE_IMPLEMENTATION
#include "quic.clog_path.c.clog.h.c"
#endif

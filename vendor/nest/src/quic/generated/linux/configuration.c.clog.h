#ifndef CLOG_DO_NOT_INCLUDE_HEADER
#include <clog.h>
#endif
#undef TRACEPOINT_PROVIDER
#define TRACEPOINT_PROVIDER CLOG_CONFIGURATION_C
#undef TRACEPOINT_PROBE_DYNAMIC_LINKAGE
#define  TRACEPOINT_PROBE_DYNAMIC_LINKAGE
#undef TRACEPOINT_INCLUDE
#define TRACEPOINT_INCLUDE "configuration.c.clog.h.lttng.h"
#if !defined(DEF_CLOG_CONFIGURATION_C) || defined(TRACEPOINT_HEADER_MULTI_READ)
#define DEF_CLOG_CONFIGURATION_C
#include <lttng/tracepoint.h>
#define __int64 __int64_t
#include "configuration.c.clog.h.lttng.h"
#endif
#include <lttng/tracepoint-event.h>
#ifndef _clog_MACRO_QuicTraceLogWarning
#define _clog_MACRO_QuicTraceLogWarning  1
#define QuicTraceLogWarning(a, ...) _clog_CAT(_clog_ARGN_SELECTOR(__VA_ARGS__), _clog_CAT(_,a(#a, __VA_ARGS__)))
#endif
#ifndef _clog_MACRO_QuicTraceLogInfo
#define _clog_MACRO_QuicTraceLogInfo  1
#define QuicTraceLogInfo(a, ...) _clog_CAT(_clog_ARGN_SELECTOR(__VA_ARGS__), _clog_CAT(_,a(#a, __VA_ARGS__)))
#endif
#ifndef _clog_MACRO_QuicTraceEvent
#define _clog_MACRO_QuicTraceEvent  1
#define QuicTraceEvent(a, ...) _clog_CAT(_clog_ARGN_SELECTOR(__VA_ARGS__), _clog_CAT(_,a(#a, __VA_ARGS__)))
#endif
#ifdef __cplusplus
extern "C" {
#endif
#ifndef _clog_4_ARGS_TRACE_ConfigurationOpenStorageFailed
#define _clog_4_ARGS_TRACE_ConfigurationOpenStorageFailed(uniqueId, encoded_arg_string, arg2, arg3)\
tracepoint(CLOG_CONFIGURATION_C, ConfigurationOpenStorageFailed , arg2, arg3);\

#endif




#ifndef _clog_4_ARGS_TRACE_ConfigurationOpenAppStorageFailed
#define _clog_4_ARGS_TRACE_ConfigurationOpenAppStorageFailed(uniqueId, encoded_arg_string, arg2, arg3)\
tracepoint(CLOG_CONFIGURATION_C, ConfigurationOpenAppStorageFailed , arg2, arg3);\

#endif




#ifndef _clog_4_ARGS_TRACE_ConfigurationSettingsUpdated
#define _clog_4_ARGS_TRACE_ConfigurationSettingsUpdated(uniqueId, encoded_arg_string, arg2, arg3)\
tracepoint(CLOG_CONFIGURATION_C, ConfigurationSettingsUpdated , arg2, arg3);\

#endif




#ifndef _clog_3_ARGS_TRACE_ConfigurationSetSettings
#define _clog_3_ARGS_TRACE_ConfigurationSetSettings(uniqueId, encoded_arg_string, arg2)\
tracepoint(CLOG_CONFIGURATION_C, ConfigurationSetSettings , arg2);\

#endif




#ifndef _clog_4_ARGS_TRACE_ApiEnter
#define _clog_4_ARGS_TRACE_ApiEnter(uniqueId, encoded_arg_string, arg2, arg3)\
tracepoint(CLOG_CONFIGURATION_C, ApiEnter , arg2, arg3);\

#endif




#ifndef _clog_4_ARGS_TRACE_AllocFailure
#define _clog_4_ARGS_TRACE_AllocFailure(uniqueId, encoded_arg_string, arg2, arg3)\
tracepoint(CLOG_CONFIGURATION_C, AllocFailure , arg2, arg3);\

#endif




#ifndef _clog_4_ARGS_TRACE_ConfigurationCreated
#define _clog_4_ARGS_TRACE_ConfigurationCreated(uniqueId, encoded_arg_string, arg2, arg3)\
tracepoint(CLOG_CONFIGURATION_C, ConfigurationCreated , arg2, arg3);\

#endif




#ifndef _clog_3_ARGS_TRACE_ApiExitStatus
#define _clog_3_ARGS_TRACE_ApiExitStatus(uniqueId, encoded_arg_string, arg2)\
tracepoint(CLOG_CONFIGURATION_C, ApiExitStatus , arg2);\

#endif




#ifndef _clog_3_ARGS_TRACE_ConfigurationCleanup
#define _clog_3_ARGS_TRACE_ConfigurationCleanup(uniqueId, encoded_arg_string, arg2)\
tracepoint(CLOG_CONFIGURATION_C, ConfigurationCleanup , arg2);\

#endif




#ifndef _clog_3_ARGS_TRACE_ConfigurationDestroyed
#define _clog_3_ARGS_TRACE_ConfigurationDestroyed(uniqueId, encoded_arg_string, arg2)\
tracepoint(CLOG_CONFIGURATION_C, ConfigurationDestroyed , arg2);\

#endif




#ifndef _clog_2_ARGS_TRACE_ApiExit
#define _clog_2_ARGS_TRACE_ApiExit(uniqueId, encoded_arg_string)\
tracepoint(CLOG_CONFIGURATION_C, ApiExit );\

#endif




#ifndef _clog_4_ARGS_TRACE_ConfigurationRundown
#define _clog_4_ARGS_TRACE_ConfigurationRundown(uniqueId, encoded_arg_string, arg2, arg3)\
tracepoint(CLOG_CONFIGURATION_C, ConfigurationRundown , arg2, arg3);\

#endif




#ifdef __cplusplus
}
#endif
#ifdef CLOG_INLINE_IMPLEMENTATION
#include "quic.clog_configuration.c.clog.h.c"
#endif

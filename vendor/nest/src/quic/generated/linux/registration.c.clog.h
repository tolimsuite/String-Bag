#ifndef CLOG_DO_NOT_INCLUDE_HEADER
#include <clog.h>
#endif
#undef TRACEPOINT_PROVIDER
#define TRACEPOINT_PROVIDER CLOG_REGISTRATION_C
#undef TRACEPOINT_PROBE_DYNAMIC_LINKAGE
#define  TRACEPOINT_PROBE_DYNAMIC_LINKAGE
#undef TRACEPOINT_INCLUDE
#define TRACEPOINT_INCLUDE "registration.c.clog.h.lttng.h"
#if !defined(DEF_CLOG_REGISTRATION_C) || defined(TRACEPOINT_HEADER_MULTI_READ)
#define DEF_CLOG_REGISTRATION_C
#include <lttng/tracepoint.h>
#define __int64 __int64_t
#include "registration.c.clog.h.lttng.h"
#endif
#include <lttng/tracepoint-event.h>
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
#ifndef _clog_3_ARGS_TRACE_RegistrationVerifierEnabled
#define _clog_3_ARGS_TRACE_RegistrationVerifierEnabled(uniqueId, encoded_arg_string, arg2)\
tracepoint(CLOG_REGISTRATION_C, RegistrationVerifierEnabled , arg2);\

#endif




#ifndef _clog_3_ARGS_TRACE_RegistrationCleanup
#define _clog_3_ARGS_TRACE_RegistrationCleanup(uniqueId, encoded_arg_string, arg2)\
tracepoint(CLOG_REGISTRATION_C, RegistrationCleanup , arg2);\

#endif




#ifndef _clog_4_ARGS_TRACE_ApiEnter
#define _clog_4_ARGS_TRACE_ApiEnter(uniqueId, encoded_arg_string, arg2, arg3)\
tracepoint(CLOG_REGISTRATION_C, ApiEnter , arg2, arg3);\

#endif




#ifndef _clog_4_ARGS_TRACE_AllocFailure
#define _clog_4_ARGS_TRACE_AllocFailure(uniqueId, encoded_arg_string, arg2, arg3)\
tracepoint(CLOG_REGISTRATION_C, AllocFailure , arg2, arg3);\

#endif




#ifndef _clog_5_ARGS_TRACE_RegistrationCreatedV2
#define _clog_5_ARGS_TRACE_RegistrationCreatedV2(uniqueId, encoded_arg_string, arg2, arg3, arg4)\
tracepoint(CLOG_REGISTRATION_C, RegistrationCreatedV2 , arg2, arg3, arg4);\

#endif




#ifndef _clog_3_ARGS_TRACE_ApiExitStatus
#define _clog_3_ARGS_TRACE_ApiExitStatus(uniqueId, encoded_arg_string, arg2)\
tracepoint(CLOG_REGISTRATION_C, ApiExitStatus , arg2);\

#endif




#ifndef _clog_2_ARGS_TRACE_ApiExit
#define _clog_2_ARGS_TRACE_ApiExit(uniqueId, encoded_arg_string)\
tracepoint(CLOG_REGISTRATION_C, ApiExit );\

#endif




#ifndef _clog_5_ARGS_TRACE_RegistrationRundownV2
#define _clog_5_ARGS_TRACE_RegistrationRundownV2(uniqueId, encoded_arg_string, arg2, arg3, arg4)\
tracepoint(CLOG_REGISTRATION_C, RegistrationRundownV2 , arg2, arg3, arg4);\

#endif




#ifdef __cplusplus
}
#endif
#ifdef CLOG_INLINE_IMPLEMENTATION
#include "quic.clog_registration.c.clog.h.c"
#endif

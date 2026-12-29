#ifndef CLOG_DO_NOT_INCLUDE_HEADER
#include <clog.h>
#endif
#undef TRACEPOINT_PROVIDER
#define TRACEPOINT_PROVIDER CLOG_TIMER_WHEEL_C
#undef TRACEPOINT_PROBE_DYNAMIC_LINKAGE
#define  TRACEPOINT_PROBE_DYNAMIC_LINKAGE
#undef TRACEPOINT_INCLUDE
#define TRACEPOINT_INCLUDE "timer_wheel.c.clog.h.lttng.h"
#if !defined(DEF_CLOG_TIMER_WHEEL_C) || defined(TRACEPOINT_HEADER_MULTI_READ)
#define DEF_CLOG_TIMER_WHEEL_C
#include <lttng/tracepoint.h>
#define __int64 __int64_t
#include "timer_wheel.c.clog.h.lttng.h"
#endif
#include <lttng/tracepoint-event.h>
#ifndef _clog_MACRO_QuicTraceLogVerbose
#define _clog_MACRO_QuicTraceLogVerbose  1
#define QuicTraceLogVerbose(a, ...) _clog_CAT(_clog_ARGN_SELECTOR(__VA_ARGS__), _clog_CAT(_,a(#a, __VA_ARGS__)))
#endif
#ifndef _clog_MACRO_QuicTraceLogConnWarning
#define _clog_MACRO_QuicTraceLogConnWarning  1
#define QuicTraceLogConnWarning(a, ...) _clog_CAT(_clog_ARGN_SELECTOR(__VA_ARGS__), _clog_CAT(_,a(#a, __VA_ARGS__)))
#endif
#ifndef _clog_MACRO_QuicTraceEvent
#define _clog_MACRO_QuicTraceEvent  1
#define QuicTraceEvent(a, ...) _clog_CAT(_clog_ARGN_SELECTOR(__VA_ARGS__), _clog_CAT(_,a(#a, __VA_ARGS__)))
#endif
#ifdef __cplusplus
extern "C" {
#endif
#ifndef _clog_4_ARGS_TRACE_TimerWheelResize
#define _clog_4_ARGS_TRACE_TimerWheelResize(uniqueId, encoded_arg_string, arg2, arg3)\
tracepoint(CLOG_TIMER_WHEEL_C, TimerWheelResize , arg2, arg3);\

#endif




#ifndef _clog_3_ARGS_TRACE_TimerWheelNextExpirationNull
#define _clog_3_ARGS_TRACE_TimerWheelNextExpirationNull(uniqueId, encoded_arg_string, arg2)\
tracepoint(CLOG_TIMER_WHEEL_C, TimerWheelNextExpirationNull , arg2);\

#endif




#ifndef _clog_5_ARGS_TRACE_TimerWheelNextExpiration
#define _clog_5_ARGS_TRACE_TimerWheelNextExpiration(uniqueId, encoded_arg_string, arg2, arg3, arg4)\
tracepoint(CLOG_TIMER_WHEEL_C, TimerWheelNextExpiration , arg2, arg3, arg4);\

#endif




#ifndef _clog_4_ARGS_TRACE_TimerWheelRemoveConnection
#define _clog_4_ARGS_TRACE_TimerWheelRemoveConnection(uniqueId, encoded_arg_string, arg2, arg3)\
tracepoint(CLOG_TIMER_WHEEL_C, TimerWheelRemoveConnection , arg2, arg3);\

#endif




#ifndef _clog_4_ARGS_TRACE_TimerWheelUpdateConnection
#define _clog_4_ARGS_TRACE_TimerWheelUpdateConnection(uniqueId, encoded_arg_string, arg2, arg3)\
tracepoint(CLOG_TIMER_WHEEL_C, TimerWheelUpdateConnection , arg2, arg3);\

#endif




#ifndef _clog_3_ARGS_TRACE_StillInTimerWheel
#define _clog_3_ARGS_TRACE_StillInTimerWheel(uniqueId, arg1, encoded_arg_string)\
tracepoint(CLOG_TIMER_WHEEL_C, StillInTimerWheel , arg1);\

#endif




#ifndef _clog_4_ARGS_TRACE_AllocFailure
#define _clog_4_ARGS_TRACE_AllocFailure(uniqueId, encoded_arg_string, arg2, arg3)\
tracepoint(CLOG_TIMER_WHEEL_C, AllocFailure , arg2, arg3);\

#endif




#ifdef __cplusplus
}
#endif
#ifdef CLOG_INLINE_IMPLEMENTATION
#include "quic.clog_timer_wheel.c.clog.h.c"
#endif

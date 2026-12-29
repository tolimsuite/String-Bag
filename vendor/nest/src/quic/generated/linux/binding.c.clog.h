#ifndef CLOG_DO_NOT_INCLUDE_HEADER
#include <clog.h>
#endif
#undef TRACEPOINT_PROVIDER
#define TRACEPOINT_PROVIDER CLOG_BINDING_C
#undef TRACEPOINT_PROBE_DYNAMIC_LINKAGE
#define  TRACEPOINT_PROBE_DYNAMIC_LINKAGE
#undef TRACEPOINT_INCLUDE
#define TRACEPOINT_INCLUDE "binding.c.clog.h.lttng.h"
#if !defined(DEF_CLOG_BINDING_C) || defined(TRACEPOINT_HEADER_MULTI_READ)
#define DEF_CLOG_BINDING_C
#include <lttng/tracepoint.h>
#define __int64 __int64_t
#include "binding.c.clog.h.lttng.h"
#endif
#include <lttng/tracepoint-event.h>
#ifndef _clog_MACRO_QuicTraceLogWarning
#define _clog_MACRO_QuicTraceLogWarning  1
#define QuicTraceLogWarning(a, ...) _clog_CAT(_clog_ARGN_SELECTOR(__VA_ARGS__), _clog_CAT(_,a(#a, __VA_ARGS__)))
#endif
#ifndef _clog_MACRO_QuicTraceLogVerbose
#define _clog_MACRO_QuicTraceLogVerbose  1
#define QuicTraceLogVerbose(a, ...) _clog_CAT(_clog_ARGN_SELECTOR(__VA_ARGS__), _clog_CAT(_,a(#a, __VA_ARGS__)))
#endif
#ifndef _clog_MACRO_QuicTraceEvent
#define _clog_MACRO_QuicTraceEvent  1
#define QuicTraceEvent(a, ...) _clog_CAT(_clog_ARGN_SELECTOR(__VA_ARGS__), _clog_CAT(_,a(#a, __VA_ARGS__)))
#endif
#ifdef __cplusplus
extern "C" {
#endif
#ifndef _clog_4_ARGS_TRACE_BindingListenerAlreadyRegistered
#define _clog_4_ARGS_TRACE_BindingListenerAlreadyRegistered(uniqueId, encoded_arg_string, arg2, arg3)\
tracepoint(CLOG_BINDING_C, BindingListenerAlreadyRegistered , arg2, arg3);\

#endif




#ifndef _clog_2_ARGS_TRACE_PacketTxVersionNegotiation
#define _clog_2_ARGS_TRACE_PacketTxVersionNegotiation(uniqueId, encoded_arg_string)\
tracepoint(CLOG_BINDING_C, PacketTxVersionNegotiation );\

#endif




#ifndef _clog_3_ARGS_TRACE_PacketTxStatelessReset
#define _clog_3_ARGS_TRACE_PacketTxStatelessReset(uniqueId, encoded_arg_string, arg2)\
tracepoint(CLOG_BINDING_C, PacketTxStatelessReset , arg2);\

#endif




#ifndef _clog_7_ARGS_TRACE_PacketTxRetry
#define _clog_7_ARGS_TRACE_PacketTxRetry(uniqueId, encoded_arg_string, arg2, arg3, arg4, arg5, arg6)\
tracepoint(CLOG_BINDING_C, PacketTxRetry , arg2, arg3, arg4, arg5, arg6);\

#endif




#ifndef _clog_3_ARGS_TRACE_BindingSendTestDrop
#define _clog_3_ARGS_TRACE_BindingSendTestDrop(uniqueId, encoded_arg_string, arg2)\
tracepoint(CLOG_BINDING_C, BindingSendTestDrop , arg2);\

#endif




#ifndef _clog_4_ARGS_TRACE_AllocFailure
#define _clog_4_ARGS_TRACE_AllocFailure(uniqueId, encoded_arg_string, arg2, arg3)\
tracepoint(CLOG_BINDING_C, AllocFailure , arg2, arg3);\

#endif




#ifndef _clog_5_ARGS_TRACE_BindingErrorStatus
#define _clog_5_ARGS_TRACE_BindingErrorStatus(uniqueId, encoded_arg_string, arg2, arg3, arg4)\
tracepoint(CLOG_BINDING_C, BindingErrorStatus , arg2, arg3, arg4);\

#endif




#ifndef _clog_8_ARGS_TRACE_BindingCreated
#define _clog_8_ARGS_TRACE_BindingCreated(uniqueId, encoded_arg_string, arg2, arg3, arg4, arg4_len, arg5, arg5_len)\
tracepoint(CLOG_BINDING_C, BindingCreated , arg2, arg3, arg4_len, arg4, arg5_len, arg5);\

#endif




#ifndef _clog_3_ARGS_TRACE_BindingCleanup
#define _clog_3_ARGS_TRACE_BindingCleanup(uniqueId, encoded_arg_string, arg2)\
tracepoint(CLOG_BINDING_C, BindingCleanup , arg2);\

#endif




#ifndef _clog_3_ARGS_TRACE_BindingDestroyed
#define _clog_3_ARGS_TRACE_BindingDestroyed(uniqueId, encoded_arg_string, arg2)\
tracepoint(CLOG_BINDING_C, BindingDestroyed , arg2);\

#endif




#ifndef _clog_8_ARGS_TRACE_BindingRundown
#define _clog_8_ARGS_TRACE_BindingRundown(uniqueId, encoded_arg_string, arg2, arg3, arg4, arg4_len, arg5, arg5_len)\
tracepoint(CLOG_BINDING_C, BindingRundown , arg2, arg3, arg4_len, arg4, arg5_len, arg5);\

#endif




#ifndef _clog_5_ARGS_TRACE_ConnNoListenerIp
#define _clog_5_ARGS_TRACE_ConnNoListenerIp(uniqueId, encoded_arg_string, arg2, arg3, arg3_len)\
tracepoint(CLOG_BINDING_C, ConnNoListenerIp , arg2, arg3_len, arg3);\

#endif




#ifndef _clog_5_ARGS_TRACE_ConnNoListenerAlpn
#define _clog_5_ARGS_TRACE_ConnNoListenerAlpn(uniqueId, encoded_arg_string, arg2, arg3, arg3_len)\
tracepoint(CLOG_BINDING_C, ConnNoListenerAlpn , arg2, arg3_len, arg3);\

#endif




#ifndef _clog_4_ARGS_TRACE_ConnError
#define _clog_4_ARGS_TRACE_ConnError(uniqueId, encoded_arg_string, arg2, arg3)\
tracepoint(CLOG_BINDING_C, ConnError , arg2, arg3);\

#endif




#ifndef _clog_4_ARGS_TRACE_BindingExecOper
#define _clog_4_ARGS_TRACE_BindingExecOper(uniqueId, encoded_arg_string, arg2, arg3)\
tracepoint(CLOG_BINDING_C, BindingExecOper , arg2, arg3);\

#endif




#ifndef _clog_3_ARGS_TRACE_PacketReceive
#define _clog_3_ARGS_TRACE_PacketReceive(uniqueId, encoded_arg_string, arg2)\
tracepoint(CLOG_BINDING_C, PacketReceive , arg2);\

#endif




#ifdef __cplusplus
}
#endif
#ifdef CLOG_INLINE_IMPLEMENTATION
#include "quic.clog_binding.c.clog.h.c"
#endif

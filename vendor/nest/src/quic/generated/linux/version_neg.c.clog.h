#ifndef CLOG_DO_NOT_INCLUDE_HEADER
#include <clog.h>
#endif
#undef TRACEPOINT_PROVIDER
#define TRACEPOINT_PROVIDER CLOG_VERSION_NEG_C
#undef TRACEPOINT_PROBE_DYNAMIC_LINKAGE
#define  TRACEPOINT_PROBE_DYNAMIC_LINKAGE
#undef TRACEPOINT_INCLUDE
#define TRACEPOINT_INCLUDE "version_neg.c.clog.h.lttng.h"
#if !defined(DEF_CLOG_VERSION_NEG_C) || defined(TRACEPOINT_HEADER_MULTI_READ)
#define DEF_CLOG_VERSION_NEG_C
#include <lttng/tracepoint.h>
#define __int64 __int64_t
#include "version_neg.c.clog.h.lttng.h"
#endif
#include <lttng/tracepoint-event.h>
#ifndef _clog_MACRO_QuicTraceLogConnError
#define _clog_MACRO_QuicTraceLogConnError  1
#define QuicTraceLogConnError(a, ...) _clog_CAT(_clog_ARGN_SELECTOR(__VA_ARGS__), _clog_CAT(_,a(#a, __VA_ARGS__)))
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
#ifndef _clog_4_ARGS_TRACE_VersionInfoDecodeFailed1
#define _clog_4_ARGS_TRACE_VersionInfoDecodeFailed1(uniqueId, arg1, encoded_arg_string, arg3)\
tracepoint(CLOG_VERSION_NEG_C, VersionInfoDecodeFailed1 , arg1, arg3);\

#endif




#ifndef _clog_4_ARGS_TRACE_VersionInfoDecodeFailed2
#define _clog_4_ARGS_TRACE_VersionInfoDecodeFailed2(uniqueId, arg1, encoded_arg_string, arg3)\
tracepoint(CLOG_VERSION_NEG_C, VersionInfoDecodeFailed2 , arg1, arg3);\

#endif




#ifndef _clog_5_ARGS_TRACE_ServerVersionInfoDecodeFailed3
#define _clog_5_ARGS_TRACE_ServerVersionInfoDecodeFailed3(uniqueId, arg1, encoded_arg_string, arg3, arg4)\
tracepoint(CLOG_VERSION_NEG_C, ServerVersionInfoDecodeFailed3 , arg1, arg3, arg4);\

#endif




#ifndef _clog_5_ARGS_TRACE_ServerVersionInfoDecodeFailed4
#define _clog_5_ARGS_TRACE_ServerVersionInfoDecodeFailed4(uniqueId, arg1, encoded_arg_string, arg3, arg4)\
tracepoint(CLOG_VERSION_NEG_C, ServerVersionInfoDecodeFailed4 , arg1, arg3, arg4);\

#endif




#ifndef _clog_5_ARGS_TRACE_ServerVersionInfoDecoded
#define _clog_5_ARGS_TRACE_ServerVersionInfoDecoded(uniqueId, arg1, encoded_arg_string, arg3, arg4)\
tracepoint(CLOG_VERSION_NEG_C, ServerVersionInfoDecoded , arg1, arg3, arg4);\

#endif




#ifndef _clog_5_ARGS_TRACE_ServerVersionNegotiationInfoEncoded
#define _clog_5_ARGS_TRACE_ServerVersionNegotiationInfoEncoded(uniqueId, arg1, encoded_arg_string, arg3, arg4)\
tracepoint(CLOG_VERSION_NEG_C, ServerVersionNegotiationInfoEncoded , arg1, arg3, arg4);\

#endif




#ifndef _clog_6_ARGS_TRACE_ClientVersionInfoEncoded
#define _clog_6_ARGS_TRACE_ClientVersionInfoEncoded(uniqueId, arg1, encoded_arg_string, arg3, arg4, arg5)\
tracepoint(CLOG_VERSION_NEG_C, ClientVersionInfoEncoded , arg1, arg3, arg4, arg5);\

#endif




#ifndef _clog_5_ARGS_TRACE_ConnVNEOtherVersionList
#define _clog_5_ARGS_TRACE_ConnVNEOtherVersionList(uniqueId, encoded_arg_string, arg2, arg3, arg3_len)\
tracepoint(CLOG_VERSION_NEG_C, ConnVNEOtherVersionList , arg2, arg3_len, arg3);\

#endif




#ifndef _clog_4_ARGS_TRACE_AllocFailure
#define _clog_4_ARGS_TRACE_AllocFailure(uniqueId, encoded_arg_string, arg2, arg3)\
tracepoint(CLOG_VERSION_NEG_C, AllocFailure , arg2, arg3);\

#endif




#ifdef __cplusplus
}
#endif
#ifdef CLOG_INLINE_IMPLEMENTATION
#include "quic.clog_version_neg.c.clog.h.c"
#endif

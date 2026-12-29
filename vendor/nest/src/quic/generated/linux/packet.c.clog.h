#ifndef CLOG_DO_NOT_INCLUDE_HEADER
#include <clog.h>
#endif
#undef TRACEPOINT_PROVIDER
#define TRACEPOINT_PROVIDER CLOG_PACKET_C
#undef TRACEPOINT_PROBE_DYNAMIC_LINKAGE
#define  TRACEPOINT_PROBE_DYNAMIC_LINKAGE
#undef TRACEPOINT_INCLUDE
#define TRACEPOINT_INCLUDE "packet.c.clog.h.lttng.h"
#if !defined(DEF_CLOG_PACKET_C) || defined(TRACEPOINT_HEADER_MULTI_READ)
#define DEF_CLOG_PACKET_C
#include <lttng/tracepoint.h>
#define __int64 __int64_t
#include "packet.c.clog.h.lttng.h"
#endif
#include <lttng/tracepoint-event.h>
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
#ifndef _clog_7_ARGS_TRACE_LogPacketVersionNegotiation
#define _clog_7_ARGS_TRACE_LogPacketVersionNegotiation(uniqueId, encoded_arg_string, arg2, arg3, arg4, arg5, arg6)\
tracepoint(CLOG_PACKET_C, LogPacketVersionNegotiation , arg2, arg3, arg4, arg5, arg6);\

#endif




#ifndef _clog_5_ARGS_TRACE_LogPacketVersionNegotiationVersion
#define _clog_5_ARGS_TRACE_LogPacketVersionNegotiationVersion(uniqueId, encoded_arg_string, arg2, arg3, arg4)\
tracepoint(CLOG_PACKET_C, LogPacketVersionNegotiationVersion , arg2, arg3, arg4);\

#endif




#ifndef _clog_8_ARGS_TRACE_LogPacketRetry
#define _clog_8_ARGS_TRACE_LogPacketRetry(uniqueId, encoded_arg_string, arg2, arg3, arg4, arg5, arg6, arg7)\
tracepoint(CLOG_PACKET_C, LogPacketRetry , arg2, arg3, arg4, arg5, arg6, arg7);\

#endif




#ifndef _clog_10_ARGS_TRACE_LogPacketLongHeaderInitial
#define _clog_10_ARGS_TRACE_LogPacketLongHeaderInitial(uniqueId, encoded_arg_string, arg2, arg3, arg4, arg5, arg6, arg7, arg8, arg9)\
tracepoint(CLOG_PACKET_C, LogPacketLongHeaderInitial , arg2, arg3, arg4, arg5, arg6, arg7, arg8, arg9);\

#endif




#ifndef _clog_10_ARGS_TRACE_LogPacketLongHeader
#define _clog_10_ARGS_TRACE_LogPacketLongHeader(uniqueId, encoded_arg_string, arg2, arg3, arg4, arg5, arg6, arg7, arg8, arg9)\
tracepoint(CLOG_PACKET_C, LogPacketLongHeader , arg2, arg3, arg4, arg5, arg6, arg7, arg8, arg9);\

#endif




#ifndef _clog_8_ARGS_TRACE_LogPacketLongHeaderUnsupported
#define _clog_8_ARGS_TRACE_LogPacketLongHeaderUnsupported(uniqueId, encoded_arg_string, arg2, arg3, arg4, arg5, arg6, arg7)\
tracepoint(CLOG_PACKET_C, LogPacketLongHeaderUnsupported , arg2, arg3, arg4, arg5, arg6, arg7);\

#endif




#ifndef _clog_9_ARGS_TRACE_LogPacketShortHeader
#define _clog_9_ARGS_TRACE_LogPacketShortHeader(uniqueId, encoded_arg_string, arg2, arg3, arg4, arg5, arg6, arg7, arg8)\
tracepoint(CLOG_PACKET_C, LogPacketShortHeader , arg2, arg3, arg4, arg5, arg6, arg7, arg8);\

#endif




#ifndef _clog_4_ARGS_TRACE_AllocFailure
#define _clog_4_ARGS_TRACE_AllocFailure(uniqueId, encoded_arg_string, arg2, arg3)\
tracepoint(CLOG_PACKET_C, AllocFailure , arg2, arg3);\

#endif




#ifndef _clog_8_ARGS_TRACE_ConnDropPacket
#define _clog_8_ARGS_TRACE_ConnDropPacket(uniqueId, encoded_arg_string, arg2, arg3, arg3_len, arg4, arg4_len, arg5)\
tracepoint(CLOG_PACKET_C, ConnDropPacket , arg2, arg3_len, arg3, arg4_len, arg4, arg5);\

#endif




#ifndef _clog_8_ARGS_TRACE_BindingDropPacket
#define _clog_8_ARGS_TRACE_BindingDropPacket(uniqueId, encoded_arg_string, arg2, arg3, arg3_len, arg4, arg4_len, arg5)\
tracepoint(CLOG_PACKET_C, BindingDropPacket , arg2, arg3_len, arg3, arg4_len, arg4, arg5);\

#endif




#ifndef _clog_9_ARGS_TRACE_ConnDropPacketEx
#define _clog_9_ARGS_TRACE_ConnDropPacketEx(uniqueId, encoded_arg_string, arg2, arg3, arg4, arg4_len, arg5, arg5_len, arg6)\
tracepoint(CLOG_PACKET_C, ConnDropPacketEx , arg2, arg3, arg4_len, arg4, arg5_len, arg5, arg6);\

#endif




#ifndef _clog_9_ARGS_TRACE_BindingDropPacketEx
#define _clog_9_ARGS_TRACE_BindingDropPacketEx(uniqueId, encoded_arg_string, arg2, arg3, arg4, arg4_len, arg5, arg5_len, arg6)\
tracepoint(CLOG_PACKET_C, BindingDropPacketEx , arg2, arg3, arg4_len, arg4, arg5_len, arg5, arg6);\

#endif




#ifdef __cplusplus
}
#endif
#ifdef CLOG_INLINE_IMPLEMENTATION
#include "quic.clog_packet.c.clog.h.c"
#endif

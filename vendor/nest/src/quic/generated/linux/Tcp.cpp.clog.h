#ifndef CLOG_DO_NOT_INCLUDE_HEADER
#include <clog.h>
#endif
#undef TRACEPOINT_PROVIDER
#define TRACEPOINT_PROVIDER CLOG_TCP_CPP
#undef TRACEPOINT_PROBE_DYNAMIC_LINKAGE
#define  TRACEPOINT_PROBE_DYNAMIC_LINKAGE
#undef TRACEPOINT_INCLUDE
#define TRACEPOINT_INCLUDE "Tcp.cpp.clog.h.lttng.h"
#if !defined(DEF_CLOG_TCP_CPP) || defined(TRACEPOINT_HEADER_MULTI_READ)
#define DEF_CLOG_TCP_CPP
#include <lttng/tracepoint.h>
#define __int64 __int64_t
#include "Tcp.cpp.clog.h.lttng.h"
#endif
#include <lttng/tracepoint-event.h>
#ifndef _clog_MACRO_QuicTraceLogVerbose
#define _clog_MACRO_QuicTraceLogVerbose  1
#define QuicTraceLogVerbose(a, ...) _clog_CAT(_clog_ARGN_SELECTOR(__VA_ARGS__), _clog_CAT(_,a(#a, __VA_ARGS__)))
#endif
#ifdef __cplusplus
extern "C" {
#endif
#ifndef _clog_3_ARGS_TRACE_PerfTcpCreateClient
#define _clog_3_ARGS_TRACE_PerfTcpCreateClient(uniqueId, encoded_arg_string, arg2)\
tracepoint(CLOG_TCP_CPP, PerfTcpCreateClient , arg2);\

#endif




#ifndef _clog_3_ARGS_TRACE_PerfTcpCreateServer
#define _clog_3_ARGS_TRACE_PerfTcpCreateServer(uniqueId, encoded_arg_string, arg2)\
tracepoint(CLOG_TCP_CPP, PerfTcpCreateServer , arg2);\

#endif




#ifndef _clog_3_ARGS_TRACE_PerfTcpDestroyed
#define _clog_3_ARGS_TRACE_PerfTcpDestroyed(uniqueId, encoded_arg_string, arg2)\
tracepoint(CLOG_TCP_CPP, PerfTcpDestroyed , arg2);\

#endif




#ifndef _clog_4_ARGS_TRACE_PerfTcpConnectCallback
#define _clog_4_ARGS_TRACE_PerfTcpConnectCallback(uniqueId, encoded_arg_string, arg2, arg3)\
tracepoint(CLOG_TCP_CPP, PerfTcpConnectCallback , arg2, arg3);\

#endif




#ifndef _clog_3_ARGS_TRACE_PerfTcpReceiveCallback
#define _clog_3_ARGS_TRACE_PerfTcpReceiveCallback(uniqueId, encoded_arg_string, arg2)\
tracepoint(CLOG_TCP_CPP, PerfTcpReceiveCallback , arg2);\

#endif




#ifndef _clog_4_ARGS_TRACE_PerfTcpSendCompleteCallback
#define _clog_4_ARGS_TRACE_PerfTcpSendCompleteCallback(uniqueId, encoded_arg_string, arg2, arg3)\
tracepoint(CLOG_TCP_CPP, PerfTcpSendCompleteCallback , arg2, arg3);\

#endif




#ifndef _clog_3_ARGS_TRACE_PerfTcpAppAccept
#define _clog_3_ARGS_TRACE_PerfTcpAppAccept(uniqueId, encoded_arg_string, arg2)\
tracepoint(CLOG_TCP_CPP, PerfTcpAppAccept , arg2);\

#endif




#ifndef _clog_3_ARGS_TRACE_PerfTcpStartTls
#define _clog_3_ARGS_TRACE_PerfTcpStartTls(uniqueId, encoded_arg_string, arg2)\
tracepoint(CLOG_TCP_CPP, PerfTcpStartTls , arg2);\

#endif




#ifndef _clog_3_ARGS_TRACE_PerfTcpAppConnect
#define _clog_3_ARGS_TRACE_PerfTcpAppConnect(uniqueId, encoded_arg_string, arg2)\
tracepoint(CLOG_TCP_CPP, PerfTcpAppConnect , arg2);\

#endif




#ifndef _clog_3_ARGS_TRACE_PerfTcpAppDisconnect
#define _clog_3_ARGS_TRACE_PerfTcpAppDisconnect(uniqueId, encoded_arg_string, arg2)\
tracepoint(CLOG_TCP_CPP, PerfTcpAppDisconnect , arg2);\

#endif




#ifndef _clog_7_ARGS_TRACE_PerfTcpAppReceive
#define _clog_7_ARGS_TRACE_PerfTcpAppReceive(uniqueId, encoded_arg_string, arg2, arg3, arg4, arg5, arg6)\
tracepoint(CLOG_TCP_CPP, PerfTcpAppReceive , arg2, arg3, arg4, arg5, arg6);\

#endif




#ifndef _clog_7_ARGS_TRACE_PerfTcpSendFrame
#define _clog_7_ARGS_TRACE_PerfTcpSendFrame(uniqueId, encoded_arg_string, arg2, arg3, arg4, arg5, arg6)\
tracepoint(CLOG_TCP_CPP, PerfTcpSendFrame , arg2, arg3, arg4, arg5, arg6);\

#endif




#ifndef _clog_4_ARGS_TRACE_PerfTcpAppSendComplete
#define _clog_4_ARGS_TRACE_PerfTcpAppSendComplete(uniqueId, encoded_arg_string, arg2, arg3)\
tracepoint(CLOG_TCP_CPP, PerfTcpAppSendComplete , arg2, arg3);\

#endif




#ifndef _clog_7_ARGS_TRACE_PerfTcpAppSend
#define _clog_7_ARGS_TRACE_PerfTcpAppSend(uniqueId, encoded_arg_string, arg2, arg3, arg4, arg5, arg6)\
tracepoint(CLOG_TCP_CPP, PerfTcpAppSend , arg2, arg3, arg4, arg5, arg6);\

#endif




#ifndef _clog_3_ARGS_TRACE_PerfTcpAppClose
#define _clog_3_ARGS_TRACE_PerfTcpAppClose(uniqueId, encoded_arg_string, arg2)\
tracepoint(CLOG_TCP_CPP, PerfTcpAppClose , arg2);\

#endif




#ifdef __cplusplus
}
#endif
#ifdef CLOG_INLINE_IMPLEMENTATION
#include "quic.clog_Tcp.cpp.clog.h.c"
#endif

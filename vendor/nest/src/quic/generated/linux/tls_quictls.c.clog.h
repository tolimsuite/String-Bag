#ifndef CLOG_DO_NOT_INCLUDE_HEADER
#include <clog.h>
#endif
#undef TRACEPOINT_PROVIDER
#define TRACEPOINT_PROVIDER CLOG_TLS_QUICTLS_C
#undef TRACEPOINT_PROBE_DYNAMIC_LINKAGE
#define  TRACEPOINT_PROBE_DYNAMIC_LINKAGE
#undef TRACEPOINT_INCLUDE
#define TRACEPOINT_INCLUDE "tls_quictls.c.clog.h.lttng.h"
#if !defined(DEF_CLOG_TLS_QUICTLS_C) || defined(TRACEPOINT_HEADER_MULTI_READ)
#define DEF_CLOG_TLS_QUICTLS_C
#include <lttng/tracepoint.h>
#define __int64 __int64_t
#include "tls_quictls.c.clog.h.lttng.h"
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
#ifndef _clog_5_ARGS_TRACE_OpenSslAlert
#define _clog_5_ARGS_TRACE_OpenSslAlert(uniqueId, arg1, encoded_arg_string, arg3, arg4)\
tracepoint(CLOG_TLS_QUICTLS_C, OpenSslAlert , arg1, arg3, arg4);\

#endif




#ifndef _clog_4_ARGS_TRACE_OpenSslQuicDataErrorStr
#define _clog_4_ARGS_TRACE_OpenSslQuicDataErrorStr(uniqueId, arg1, encoded_arg_string, arg3)\
tracepoint(CLOG_TLS_QUICTLS_C, OpenSslQuicDataErrorStr , arg1, arg3);\

#endif




#ifndef _clog_6_ARGS_TRACE_OpenSslHandshakeErrorStr
#define _clog_6_ARGS_TRACE_OpenSslHandshakeErrorStr(uniqueId, arg1, encoded_arg_string, arg3, arg4, arg5)\
tracepoint(CLOG_TLS_QUICTLS_C, OpenSslHandshakeErrorStr , arg1, arg3, arg4, arg5);\

#endif




#ifndef _clog_4_ARGS_TRACE_OpenSslHandshakeError
#define _clog_4_ARGS_TRACE_OpenSslHandshakeError(uniqueId, arg1, encoded_arg_string, arg3)\
tracepoint(CLOG_TLS_QUICTLS_C, OpenSslHandshakeError , arg1, arg3);\

#endif




#ifndef _clog_3_ARGS_TRACE_OpenSslAlpnNegotiationFailure
#define _clog_3_ARGS_TRACE_OpenSslAlpnNegotiationFailure(uniqueId, arg1, encoded_arg_string)\
tracepoint(CLOG_TLS_QUICTLS_C, OpenSslAlpnNegotiationFailure , arg1);\

#endif




#ifndef _clog_3_ARGS_TRACE_OpenSslInvalidAlpnLength
#define _clog_3_ARGS_TRACE_OpenSslInvalidAlpnLength(uniqueId, arg1, encoded_arg_string)\
tracepoint(CLOG_TLS_QUICTLS_C, OpenSslInvalidAlpnLength , arg1);\

#endif




#ifndef _clog_3_ARGS_TRACE_OpenSslNoMatchingAlpn
#define _clog_3_ARGS_TRACE_OpenSslNoMatchingAlpn(uniqueId, arg1, encoded_arg_string)\
tracepoint(CLOG_TLS_QUICTLS_C, OpenSslNoMatchingAlpn , arg1);\

#endif




#ifndef _clog_3_ARGS_TRACE_OpenSslMissingTransportParameters
#define _clog_3_ARGS_TRACE_OpenSslMissingTransportParameters(uniqueId, arg1, encoded_arg_string)\
tracepoint(CLOG_TLS_QUICTLS_C, OpenSslMissingTransportParameters , arg1);\

#endif




#ifndef _clog_4_ARGS_TRACE_OpenSslHandshakeDataStart
#define _clog_4_ARGS_TRACE_OpenSslHandshakeDataStart(uniqueId, arg1, encoded_arg_string, arg3)\
tracepoint(CLOG_TLS_QUICTLS_C, OpenSslHandshakeDataStart , arg1, arg3);\

#endif




#ifndef _clog_4_ARGS_TRACE_OpenSsl1RttDataStart
#define _clog_4_ARGS_TRACE_OpenSsl1RttDataStart(uniqueId, arg1, encoded_arg_string, arg3)\
tracepoint(CLOG_TLS_QUICTLS_C, OpenSsl1RttDataStart , arg1, arg3);\

#endif




#ifndef _clog_4_ARGS_TRACE_OpenSslOnRecvTicket
#define _clog_4_ARGS_TRACE_OpenSslOnRecvTicket(uniqueId, arg1, encoded_arg_string, arg3)\
tracepoint(CLOG_TLS_QUICTLS_C, OpenSslOnRecvTicket , arg1, arg3);\

#endif




#ifndef _clog_4_ARGS_TRACE_OpenSslOnSetTicket
#define _clog_4_ARGS_TRACE_OpenSslOnSetTicket(uniqueId, arg1, encoded_arg_string, arg3)\
tracepoint(CLOG_TLS_QUICTLS_C, OpenSslOnSetTicket , arg1, arg3);\

#endif




#ifndef _clog_3_ARGS_TRACE_OpenSslHandshakeComplete
#define _clog_3_ARGS_TRACE_OpenSslHandshakeComplete(uniqueId, arg1, encoded_arg_string)\
tracepoint(CLOG_TLS_QUICTLS_C, OpenSslHandshakeComplete , arg1);\

#endif




#ifndef _clog_3_ARGS_TRACE_OpenSslHandshakeResumed
#define _clog_3_ARGS_TRACE_OpenSslHandshakeResumed(uniqueId, arg1, encoded_arg_string)\
tracepoint(CLOG_TLS_QUICTLS_C, OpenSslHandshakeResumed , arg1);\

#endif




#ifndef _clog_4_ARGS_TRACE_OpenSslNewEncryptionSecrets
#define _clog_4_ARGS_TRACE_OpenSslNewEncryptionSecrets(uniqueId, arg1, encoded_arg_string, arg3)\
tracepoint(CLOG_TLS_QUICTLS_C, OpenSslNewEncryptionSecrets , arg1, arg3);\

#endif




#ifndef _clog_5_ARGS_TRACE_OpenSslAddHandshakeData
#define _clog_5_ARGS_TRACE_OpenSslAddHandshakeData(uniqueId, arg1, encoded_arg_string, arg3, arg4)\
tracepoint(CLOG_TLS_QUICTLS_C, OpenSslAddHandshakeData , arg1, arg3, arg4);\

#endif




#ifndef _clog_4_ARGS_TRACE_OpenSslTickedDecrypted
#define _clog_4_ARGS_TRACE_OpenSslTickedDecrypted(uniqueId, arg1, encoded_arg_string, arg3)\
tracepoint(CLOG_TLS_QUICTLS_C, OpenSslTickedDecrypted , arg1, arg3);\

#endif




#ifndef _clog_4_ARGS_TRACE_OpenSslRecvTicketData
#define _clog_4_ARGS_TRACE_OpenSslRecvTicketData(uniqueId, arg1, encoded_arg_string, arg3)\
tracepoint(CLOG_TLS_QUICTLS_C, OpenSslRecvTicketData , arg1, arg3);\

#endif




#ifndef _clog_3_ARGS_TRACE_OpenSslContextCreated
#define _clog_3_ARGS_TRACE_OpenSslContextCreated(uniqueId, arg1, encoded_arg_string)\
tracepoint(CLOG_TLS_QUICTLS_C, OpenSslContextCreated , arg1);\

#endif




#ifndef _clog_3_ARGS_TRACE_OpenSslContextCleaningUp
#define _clog_3_ARGS_TRACE_OpenSslContextCleaningUp(uniqueId, arg1, encoded_arg_string)\
tracepoint(CLOG_TLS_QUICTLS_C, OpenSslContextCleaningUp , arg1);\

#endif




#ifndef _clog_4_ARGS_TRACE_OpenSslSendTicketData
#define _clog_4_ARGS_TRACE_OpenSslSendTicketData(uniqueId, arg1, encoded_arg_string, arg3)\
tracepoint(CLOG_TLS_QUICTLS_C, OpenSslSendTicketData , arg1, arg3);\

#endif




#ifndef _clog_4_ARGS_TRACE_OpenSslProcessData
#define _clog_4_ARGS_TRACE_OpenSslProcessData(uniqueId, arg1, encoded_arg_string, arg3)\
tracepoint(CLOG_TLS_QUICTLS_C, OpenSslProcessData , arg1, arg3);\

#endif




#ifndef _clog_4_ARGS_TRACE_TlsError
#define _clog_4_ARGS_TRACE_TlsError(uniqueId, encoded_arg_string, arg2, arg3)\
tracepoint(CLOG_TLS_QUICTLS_C, TlsError , arg2, arg3);\

#endif




#ifndef _clog_3_ARGS_TRACE_LibraryError
#define _clog_3_ARGS_TRACE_LibraryError(uniqueId, encoded_arg_string, arg2)\
tracepoint(CLOG_TLS_QUICTLS_C, LibraryError , arg2);\

#endif




#ifndef _clog_4_ARGS_TRACE_AllocFailure
#define _clog_4_ARGS_TRACE_AllocFailure(uniqueId, encoded_arg_string, arg2, arg3)\
tracepoint(CLOG_TLS_QUICTLS_C, AllocFailure , arg2, arg3);\

#endif




#ifndef _clog_5_ARGS_TRACE_TlsErrorStatus
#define _clog_5_ARGS_TRACE_TlsErrorStatus(uniqueId, encoded_arg_string, arg2, arg3, arg4)\
tracepoint(CLOG_TLS_QUICTLS_C, TlsErrorStatus , arg2, arg3, arg4);\

#endif




#ifndef _clog_4_ARGS_TRACE_LibraryErrorStatus
#define _clog_4_ARGS_TRACE_LibraryErrorStatus(uniqueId, encoded_arg_string, arg2, arg3)\
tracepoint(CLOG_TLS_QUICTLS_C, LibraryErrorStatus , arg2, arg3);\

#endif




#ifdef __cplusplus
}
#endif
#ifdef CLOG_INLINE_IMPLEMENTATION
#include "quic.clog_tls_quictls.c.clog.h.c"
#endif

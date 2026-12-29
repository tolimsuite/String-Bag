#ifndef CLOG_DO_NOT_INCLUDE_HEADER
#include <clog.h>
#endif
#undef TRACEPOINT_PROVIDER
#define TRACEPOINT_PROVIDER CLOG_CRYPTO_C
#undef TRACEPOINT_PROBE_DYNAMIC_LINKAGE
#define  TRACEPOINT_PROBE_DYNAMIC_LINKAGE
#undef TRACEPOINT_INCLUDE
#define TRACEPOINT_INCLUDE "crypto.c.clog.h.lttng.h"
#if !defined(DEF_CLOG_CRYPTO_C) || defined(TRACEPOINT_HEADER_MULTI_READ)
#define DEF_CLOG_CRYPTO_C
#include <lttng/tracepoint.h>
#define __int64 __int64_t
#include "crypto.c.clog.h.lttng.h"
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
#ifndef _clog_3_ARGS_TRACE_IgnoreCryptoFrame
#define _clog_3_ARGS_TRACE_IgnoreCryptoFrame(uniqueId, arg1, encoded_arg_string)\
tracepoint(CLOG_CRYPTO_C, IgnoreCryptoFrame , arg1);\

#endif




#ifndef _clog_4_ARGS_TRACE_DiscardKeyType
#define _clog_4_ARGS_TRACE_DiscardKeyType(uniqueId, arg1, encoded_arg_string, arg3)\
tracepoint(CLOG_CRYPTO_C, DiscardKeyType , arg1, arg3);\

#endif




#ifndef _clog_3_ARGS_TRACE_ZeroRttAccepted
#define _clog_3_ARGS_TRACE_ZeroRttAccepted(uniqueId, arg1, encoded_arg_string)\
tracepoint(CLOG_CRYPTO_C, ZeroRttAccepted , arg1);\

#endif




#ifndef _clog_3_ARGS_TRACE_ZeroRttRejected
#define _clog_3_ARGS_TRACE_ZeroRttRejected(uniqueId, arg1, encoded_arg_string)\
tracepoint(CLOG_CRYPTO_C, ZeroRttRejected , arg1);\

#endif




#ifndef _clog_3_ARGS_TRACE_HandshakeConfirmedServer
#define _clog_3_ARGS_TRACE_HandshakeConfirmedServer(uniqueId, arg1, encoded_arg_string)\
tracepoint(CLOG_CRYPTO_C, HandshakeConfirmedServer , arg1);\

#endif




#ifndef _clog_3_ARGS_TRACE_CustomCertValidationSuccess
#define _clog_3_ARGS_TRACE_CustomCertValidationSuccess(uniqueId, arg1, encoded_arg_string)\
tracepoint(CLOG_CRYPTO_C, CustomCertValidationSuccess , arg1);\

#endif




#ifndef _clog_9_ARGS_TRACE_CryptoDump
#define _clog_9_ARGS_TRACE_CryptoDump(uniqueId, arg1, encoded_arg_string, arg3, arg4, arg5, arg6, arg7, arg8)\
tracepoint(CLOG_CRYPTO_C, CryptoDump , arg1, arg3, arg4, arg5, arg6, arg7, arg8);\

#endif




#ifndef _clog_5_ARGS_TRACE_CryptoDumpUnacked
#define _clog_5_ARGS_TRACE_CryptoDumpUnacked(uniqueId, arg1, encoded_arg_string, arg3, arg4)\
tracepoint(CLOG_CRYPTO_C, CryptoDumpUnacked , arg1, arg3, arg4);\

#endif




#ifndef _clog_5_ARGS_TRACE_CryptoDumpUnacked2
#define _clog_5_ARGS_TRACE_CryptoDumpUnacked2(uniqueId, arg1, encoded_arg_string, arg3, arg4)\
tracepoint(CLOG_CRYPTO_C, CryptoDumpUnacked2 , arg1, arg3, arg4);\

#endif




#ifndef _clog_3_ARGS_TRACE_NoMoreRoomForCrypto
#define _clog_3_ARGS_TRACE_NoMoreRoomForCrypto(uniqueId, arg1, encoded_arg_string)\
tracepoint(CLOG_CRYPTO_C, NoMoreRoomForCrypto , arg1);\

#endif




#ifndef _clog_5_ARGS_TRACE_AddCryptoFrame
#define _clog_5_ARGS_TRACE_AddCryptoFrame(uniqueId, arg1, encoded_arg_string, arg3, arg4)\
tracepoint(CLOG_CRYPTO_C, AddCryptoFrame , arg1, arg3, arg4);\

#endif




#ifndef _clog_5_ARGS_TRACE_RecoverCrypto
#define _clog_5_ARGS_TRACE_RecoverCrypto(uniqueId, arg1, encoded_arg_string, arg3, arg4)\
tracepoint(CLOG_CRYPTO_C, RecoverCrypto , arg1, arg3, arg4);\

#endif




#ifndef _clog_5_ARGS_TRACE_AckCrypto
#define _clog_5_ARGS_TRACE_AckCrypto(uniqueId, arg1, encoded_arg_string, arg3, arg4)\
tracepoint(CLOG_CRYPTO_C, AckCrypto , arg1, arg3, arg4);\

#endif




#ifndef _clog_6_ARGS_TRACE_RecvCrypto
#define _clog_6_ARGS_TRACE_RecvCrypto(uniqueId, arg1, encoded_arg_string, arg3, arg4, arg5)\
tracepoint(CLOG_CRYPTO_C, RecvCrypto , arg1, arg3, arg4, arg5);\

#endif




#ifndef _clog_4_ARGS_TRACE_IndicateConnected
#define _clog_4_ARGS_TRACE_IndicateConnected(uniqueId, arg1, encoded_arg_string, arg3)\
tracepoint(CLOG_CRYPTO_C, IndicateConnected , arg1, arg3);\

#endif




#ifndef _clog_4_ARGS_TRACE_DrainCrypto
#define _clog_4_ARGS_TRACE_DrainCrypto(uniqueId, arg1, encoded_arg_string, arg3)\
tracepoint(CLOG_CRYPTO_C, DrainCrypto , arg1, arg3);\

#endif




#ifndef _clog_3_ARGS_TRACE_CryptoNotReady
#define _clog_3_ARGS_TRACE_CryptoNotReady(uniqueId, arg1, encoded_arg_string)\
tracepoint(CLOG_CRYPTO_C, CryptoNotReady , arg1);\

#endif




#ifndef _clog_3_ARGS_TRACE_EncodeCRStart
#define _clog_3_ARGS_TRACE_EncodeCRStart(uniqueId, arg1, encoded_arg_string)\
tracepoint(CLOG_CRYPTO_C, EncodeCRStart , arg1);\

#endif




#ifndef _clog_4_ARGS_TRACE_DecodeCRStart
#define _clog_4_ARGS_TRACE_DecodeCRStart(uniqueId, arg1, encoded_arg_string, arg3)\
tracepoint(CLOG_CRYPTO_C, DecodeCRStart , arg1, arg3);\

#endif




#ifndef _clog_4_ARGS_TRACE_AllocFailure
#define _clog_4_ARGS_TRACE_AllocFailure(uniqueId, encoded_arg_string, arg2, arg3)\
tracepoint(CLOG_CRYPTO_C, AllocFailure , arg2, arg3);\

#endif




#ifndef _clog_5_ARGS_TRACE_ConnErrorStatus
#define _clog_5_ARGS_TRACE_ConnErrorStatus(uniqueId, encoded_arg_string, arg2, arg3, arg4)\
tracepoint(CLOG_CRYPTO_C, ConnErrorStatus , arg2, arg3, arg4);\

#endif




#ifndef _clog_4_ARGS_TRACE_ConnError
#define _clog_4_ARGS_TRACE_ConnError(uniqueId, encoded_arg_string, arg2, arg3)\
tracepoint(CLOG_CRYPTO_C, ConnError , arg2, arg3);\

#endif




#ifndef _clog_4_ARGS_TRACE_ConnWriteKeyUpdated
#define _clog_4_ARGS_TRACE_ConnWriteKeyUpdated(uniqueId, encoded_arg_string, arg2, arg3)\
tracepoint(CLOG_CRYPTO_C, ConnWriteKeyUpdated , arg2, arg3);\

#endif




#ifndef _clog_4_ARGS_TRACE_ConnReadKeyUpdated
#define _clog_4_ARGS_TRACE_ConnReadKeyUpdated(uniqueId, encoded_arg_string, arg2, arg3)\
tracepoint(CLOG_CRYPTO_C, ConnReadKeyUpdated , arg2, arg3);\

#endif




#ifndef _clog_3_ARGS_TRACE_ConnHandshakeComplete
#define _clog_3_ARGS_TRACE_ConnHandshakeComplete(uniqueId, encoded_arg_string, arg2)\
tracepoint(CLOG_CRYPTO_C, ConnHandshakeComplete , arg2);\

#endif




#ifndef _clog_6_ARGS_TRACE_ConnSourceCidRemoved
#define _clog_6_ARGS_TRACE_ConnSourceCidRemoved(uniqueId, encoded_arg_string, arg2, arg3, arg4, arg4_len)\
tracepoint(CLOG_CRYPTO_C, ConnSourceCidRemoved , arg2, arg3, arg4_len, arg4);\

#endif




#ifndef _clog_3_ARGS_TRACE_ConnNewPacketKeys
#define _clog_3_ARGS_TRACE_ConnNewPacketKeys(uniqueId, encoded_arg_string, arg2)\
tracepoint(CLOG_CRYPTO_C, ConnNewPacketKeys , arg2);\

#endif




#ifndef _clog_4_ARGS_TRACE_ConnKeyPhaseChange
#define _clog_4_ARGS_TRACE_ConnKeyPhaseChange(uniqueId, encoded_arg_string, arg2, arg3)\
tracepoint(CLOG_CRYPTO_C, ConnKeyPhaseChange , arg2, arg3);\

#endif




#ifdef __cplusplus
}
#endif
#ifdef CLOG_INLINE_IMPLEMENTATION
#include "quic.clog_crypto.c.clog.h.c"
#endif

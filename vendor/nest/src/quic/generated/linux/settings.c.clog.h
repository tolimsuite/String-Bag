#ifndef CLOG_DO_NOT_INCLUDE_HEADER
#include <clog.h>
#endif
#undef TRACEPOINT_PROVIDER
#define TRACEPOINT_PROVIDER CLOG_SETTINGS_C
#undef TRACEPOINT_PROBE_DYNAMIC_LINKAGE
#define  TRACEPOINT_PROBE_DYNAMIC_LINKAGE
#undef TRACEPOINT_INCLUDE
#define TRACEPOINT_INCLUDE "settings.c.clog.h.lttng.h"
#if !defined(DEF_CLOG_SETTINGS_C) || defined(TRACEPOINT_HEADER_MULTI_READ)
#define DEF_CLOG_SETTINGS_C
#include <lttng/tracepoint.h>
#define __int64 __int64_t
#include "settings.c.clog.h.lttng.h"
#endif
#include <lttng/tracepoint-event.h>
#ifndef _clog_MACRO_QuicTraceLogVerbose
#define _clog_MACRO_QuicTraceLogVerbose  1
#define QuicTraceLogVerbose(a, ...) _clog_CAT(_clog_ARGN_SELECTOR(__VA_ARGS__), _clog_CAT(_,a(#a, __VA_ARGS__)))
#endif
#ifndef _clog_MACRO_QuicTraceLogError
#define _clog_MACRO_QuicTraceLogError  1
#define QuicTraceLogError(a, ...) _clog_CAT(_clog_ARGN_SELECTOR(__VA_ARGS__), _clog_CAT(_,a(#a, __VA_ARGS__)))
#endif
#ifndef _clog_MACRO_QuicTraceEvent
#define _clog_MACRO_QuicTraceEvent  1
#define QuicTraceEvent(a, ...) _clog_CAT(_clog_ARGN_SELECTOR(__VA_ARGS__), _clog_CAT(_,a(#a, __VA_ARGS__)))
#endif
#ifdef __cplusplus
extern "C" {
#endif
#ifndef _clog_3_ARGS_TRACE_SettingDumpSendBufferingEnabled
#define _clog_3_ARGS_TRACE_SettingDumpSendBufferingEnabled(uniqueId, encoded_arg_string, arg2)\
tracepoint(CLOG_SETTINGS_C, SettingDumpSendBufferingEnabled , arg2);\

#endif




#ifndef _clog_3_ARGS_TRACE_SettingDumpPacingEnabled
#define _clog_3_ARGS_TRACE_SettingDumpPacingEnabled(uniqueId, encoded_arg_string, arg2)\
tracepoint(CLOG_SETTINGS_C, SettingDumpPacingEnabled , arg2);\

#endif




#ifndef _clog_3_ARGS_TRACE_SettingDumpMigrationEnabled
#define _clog_3_ARGS_TRACE_SettingDumpMigrationEnabled(uniqueId, encoded_arg_string, arg2)\
tracepoint(CLOG_SETTINGS_C, SettingDumpMigrationEnabled , arg2);\

#endif




#ifndef _clog_3_ARGS_TRACE_SettingDumpDatagramReceiveEnabled
#define _clog_3_ARGS_TRACE_SettingDumpDatagramReceiveEnabled(uniqueId, encoded_arg_string, arg2)\
tracepoint(CLOG_SETTINGS_C, SettingDumpDatagramReceiveEnabled , arg2);\

#endif




#ifndef _clog_3_ARGS_TRACE_SettingDumpMaxOperationsPerDrain
#define _clog_3_ARGS_TRACE_SettingDumpMaxOperationsPerDrain(uniqueId, encoded_arg_string, arg2)\
tracepoint(CLOG_SETTINGS_C, SettingDumpMaxOperationsPerDrain , arg2);\

#endif




#ifndef _clog_3_ARGS_TRACE_SettingDumpRetryMemoryLimit
#define _clog_3_ARGS_TRACE_SettingDumpRetryMemoryLimit(uniqueId, encoded_arg_string, arg2)\
tracepoint(CLOG_SETTINGS_C, SettingDumpRetryMemoryLimit , arg2);\

#endif




#ifndef _clog_3_ARGS_TRACE_SettingDumpLoadBalancingMode
#define _clog_3_ARGS_TRACE_SettingDumpLoadBalancingMode(uniqueId, encoded_arg_string, arg2)\
tracepoint(CLOG_SETTINGS_C, SettingDumpLoadBalancingMode , arg2);\

#endif




#ifndef _clog_3_ARGS_TRACE_SettingDumpFixedServerID
#define _clog_3_ARGS_TRACE_SettingDumpFixedServerID(uniqueId, encoded_arg_string, arg2)\
tracepoint(CLOG_SETTINGS_C, SettingDumpFixedServerID , arg2);\

#endif




#ifndef _clog_3_ARGS_TRACE_SettingDumpMaxStatelessOperations
#define _clog_3_ARGS_TRACE_SettingDumpMaxStatelessOperations(uniqueId, encoded_arg_string, arg2)\
tracepoint(CLOG_SETTINGS_C, SettingDumpMaxStatelessOperations , arg2);\

#endif




#ifndef _clog_3_ARGS_TRACE_SettingDumpMaxWorkerQueueDelayUs
#define _clog_3_ARGS_TRACE_SettingDumpMaxWorkerQueueDelayUs(uniqueId, encoded_arg_string, arg2)\
tracepoint(CLOG_SETTINGS_C, SettingDumpMaxWorkerQueueDelayUs , arg2);\

#endif




#ifndef _clog_3_ARGS_TRACE_SettingDumpInitialWindowPackets
#define _clog_3_ARGS_TRACE_SettingDumpInitialWindowPackets(uniqueId, encoded_arg_string, arg2)\
tracepoint(CLOG_SETTINGS_C, SettingDumpInitialWindowPackets , arg2);\

#endif




#ifndef _clog_3_ARGS_TRACE_SettingDumpSendIdleTimeoutMs
#define _clog_3_ARGS_TRACE_SettingDumpSendIdleTimeoutMs(uniqueId, encoded_arg_string, arg2)\
tracepoint(CLOG_SETTINGS_C, SettingDumpSendIdleTimeoutMs , arg2);\

#endif




#ifndef _clog_3_ARGS_TRACE_SettingDumpInitialRttMs
#define _clog_3_ARGS_TRACE_SettingDumpInitialRttMs(uniqueId, encoded_arg_string, arg2)\
tracepoint(CLOG_SETTINGS_C, SettingDumpInitialRttMs , arg2);\

#endif




#ifndef _clog_3_ARGS_TRACE_SettingDumpMaxAckDelayMs
#define _clog_3_ARGS_TRACE_SettingDumpMaxAckDelayMs(uniqueId, encoded_arg_string, arg2)\
tracepoint(CLOG_SETTINGS_C, SettingDumpMaxAckDelayMs , arg2);\

#endif




#ifndef _clog_3_ARGS_TRACE_SettingDumpDisconnectTimeoutMs
#define _clog_3_ARGS_TRACE_SettingDumpDisconnectTimeoutMs(uniqueId, encoded_arg_string, arg2)\
tracepoint(CLOG_SETTINGS_C, SettingDumpDisconnectTimeoutMs , arg2);\

#endif




#ifndef _clog_3_ARGS_TRACE_SettingDumpKeepAliveIntervalMs
#define _clog_3_ARGS_TRACE_SettingDumpKeepAliveIntervalMs(uniqueId, encoded_arg_string, arg2)\
tracepoint(CLOG_SETTINGS_C, SettingDumpKeepAliveIntervalMs , arg2);\

#endif




#ifndef _clog_3_ARGS_TRACE_SettingDumpIdleTimeoutMs
#define _clog_3_ARGS_TRACE_SettingDumpIdleTimeoutMs(uniqueId, encoded_arg_string, arg2)\
tracepoint(CLOG_SETTINGS_C, SettingDumpIdleTimeoutMs , arg2);\

#endif




#ifndef _clog_3_ARGS_TRACE_SettingDumpHandshakeIdleTimeoutMs
#define _clog_3_ARGS_TRACE_SettingDumpHandshakeIdleTimeoutMs(uniqueId, encoded_arg_string, arg2)\
tracepoint(CLOG_SETTINGS_C, SettingDumpHandshakeIdleTimeoutMs , arg2);\

#endif




#ifndef _clog_3_ARGS_TRACE_SettingDumpBidiStreamCount
#define _clog_3_ARGS_TRACE_SettingDumpBidiStreamCount(uniqueId, encoded_arg_string, arg2)\
tracepoint(CLOG_SETTINGS_C, SettingDumpBidiStreamCount , arg2);\

#endif




#ifndef _clog_3_ARGS_TRACE_SettingDumpUnidiStreamCount
#define _clog_3_ARGS_TRACE_SettingDumpUnidiStreamCount(uniqueId, encoded_arg_string, arg2)\
tracepoint(CLOG_SETTINGS_C, SettingDumpUnidiStreamCount , arg2);\

#endif




#ifndef _clog_3_ARGS_TRACE_SettingDumpTlsClientMaxSendBuffer
#define _clog_3_ARGS_TRACE_SettingDumpTlsClientMaxSendBuffer(uniqueId, encoded_arg_string, arg2)\
tracepoint(CLOG_SETTINGS_C, SettingDumpTlsClientMaxSendBuffer , arg2);\

#endif




#ifndef _clog_3_ARGS_TRACE_SettingDumpTlsServerMaxSendBuffer
#define _clog_3_ARGS_TRACE_SettingDumpTlsServerMaxSendBuffer(uniqueId, encoded_arg_string, arg2)\
tracepoint(CLOG_SETTINGS_C, SettingDumpTlsServerMaxSendBuffer , arg2);\

#endif




#ifndef _clog_3_ARGS_TRACE_SettingDumpStreamRecvWindowDefault
#define _clog_3_ARGS_TRACE_SettingDumpStreamRecvWindowDefault(uniqueId, encoded_arg_string, arg2)\
tracepoint(CLOG_SETTINGS_C, SettingDumpStreamRecvWindowDefault , arg2);\

#endif




#ifndef _clog_3_ARGS_TRACE_SettingDumpStreamRecvWindowBidiLocalDefault
#define _clog_3_ARGS_TRACE_SettingDumpStreamRecvWindowBidiLocalDefault(uniqueId, encoded_arg_string, arg2)\
tracepoint(CLOG_SETTINGS_C, SettingDumpStreamRecvWindowBidiLocalDefault , arg2);\

#endif




#ifndef _clog_3_ARGS_TRACE_SettingDumpStreamRecvWindowBidiRemoteDefault
#define _clog_3_ARGS_TRACE_SettingDumpStreamRecvWindowBidiRemoteDefault(uniqueId, encoded_arg_string, arg2)\
tracepoint(CLOG_SETTINGS_C, SettingDumpStreamRecvWindowBidiRemoteDefault , arg2);\

#endif




#ifndef _clog_3_ARGS_TRACE_SettingDumpStreamRecvWindowUnidiDefault
#define _clog_3_ARGS_TRACE_SettingDumpStreamRecvWindowUnidiDefault(uniqueId, encoded_arg_string, arg2)\
tracepoint(CLOG_SETTINGS_C, SettingDumpStreamRecvWindowUnidiDefault , arg2);\

#endif




#ifndef _clog_3_ARGS_TRACE_SettingDumpConnFlowControlWindow
#define _clog_3_ARGS_TRACE_SettingDumpConnFlowControlWindow(uniqueId, encoded_arg_string, arg2)\
tracepoint(CLOG_SETTINGS_C, SettingDumpConnFlowControlWindow , arg2);\

#endif




#ifndef _clog_3_ARGS_TRACE_SettingDumpMaxBytesPerKey
#define _clog_3_ARGS_TRACE_SettingDumpMaxBytesPerKey(uniqueId, encoded_arg_string, arg2)\
tracepoint(CLOG_SETTINGS_C, SettingDumpMaxBytesPerKey , arg2);\

#endif




#ifndef _clog_3_ARGS_TRACE_SettingDumpServerResumptionLevel
#define _clog_3_ARGS_TRACE_SettingDumpServerResumptionLevel(uniqueId, encoded_arg_string, arg2)\
tracepoint(CLOG_SETTINGS_C, SettingDumpServerResumptionLevel , arg2);\

#endif




#ifndef _clog_3_ARGS_TRACE_SettingDumpVersionNegoExtEnabled
#define _clog_3_ARGS_TRACE_SettingDumpVersionNegoExtEnabled(uniqueId, encoded_arg_string, arg2)\
tracepoint(CLOG_SETTINGS_C, SettingDumpVersionNegoExtEnabled , arg2);\

#endif




#ifndef _clog_3_ARGS_TRACE_SettingDumpAcceptedVersionsLength
#define _clog_3_ARGS_TRACE_SettingDumpAcceptedVersionsLength(uniqueId, encoded_arg_string, arg2)\
tracepoint(CLOG_SETTINGS_C, SettingDumpAcceptedVersionsLength , arg2);\

#endif




#ifndef _clog_3_ARGS_TRACE_SettingDumpOfferedVersionsLength
#define _clog_3_ARGS_TRACE_SettingDumpOfferedVersionsLength(uniqueId, encoded_arg_string, arg2)\
tracepoint(CLOG_SETTINGS_C, SettingDumpOfferedVersionsLength , arg2);\

#endif




#ifndef _clog_4_ARGS_TRACE_SettingDumpAcceptableVersions
#define _clog_4_ARGS_TRACE_SettingDumpAcceptableVersions(uniqueId, encoded_arg_string, arg2, arg3)\
tracepoint(CLOG_SETTINGS_C, SettingDumpAcceptableVersions , arg2, arg3);\

#endif




#ifndef _clog_4_ARGS_TRACE_SettingDumpOfferedVersions
#define _clog_4_ARGS_TRACE_SettingDumpOfferedVersions(uniqueId, encoded_arg_string, arg2, arg3)\
tracepoint(CLOG_SETTINGS_C, SettingDumpOfferedVersions , arg2, arg3);\

#endif




#ifndef _clog_4_ARGS_TRACE_SettingDumpFullyDeployedVersions
#define _clog_4_ARGS_TRACE_SettingDumpFullyDeployedVersions(uniqueId, encoded_arg_string, arg2, arg3)\
tracepoint(CLOG_SETTINGS_C, SettingDumpFullyDeployedVersions , arg2, arg3);\

#endif




#ifndef _clog_3_ARGS_TRACE_SettingDumpMinimumMtu
#define _clog_3_ARGS_TRACE_SettingDumpMinimumMtu(uniqueId, encoded_arg_string, arg2)\
tracepoint(CLOG_SETTINGS_C, SettingDumpMinimumMtu , arg2);\

#endif




#ifndef _clog_3_ARGS_TRACE_SettingDumpMaximumMtu
#define _clog_3_ARGS_TRACE_SettingDumpMaximumMtu(uniqueId, encoded_arg_string, arg2)\
tracepoint(CLOG_SETTINGS_C, SettingDumpMaximumMtu , arg2);\

#endif




#ifndef _clog_3_ARGS_TRACE_SettingDumpMtuCompleteTimeout
#define _clog_3_ARGS_TRACE_SettingDumpMtuCompleteTimeout(uniqueId, encoded_arg_string, arg2)\
tracepoint(CLOG_SETTINGS_C, SettingDumpMtuCompleteTimeout , arg2);\

#endif




#ifndef _clog_3_ARGS_TRACE_SettingDumpMtuMissingProbeCount
#define _clog_3_ARGS_TRACE_SettingDumpMtuMissingProbeCount(uniqueId, encoded_arg_string, arg2)\
tracepoint(CLOG_SETTINGS_C, SettingDumpMtuMissingProbeCount , arg2);\

#endif




#ifndef _clog_3_ARGS_TRACE_SettingDumpMaxBindingStatelessOper
#define _clog_3_ARGS_TRACE_SettingDumpMaxBindingStatelessOper(uniqueId, encoded_arg_string, arg2)\
tracepoint(CLOG_SETTINGS_C, SettingDumpMaxBindingStatelessOper , arg2);\

#endif




#ifndef _clog_3_ARGS_TRACE_SettingDumpStatelessOperExpirMs
#define _clog_3_ARGS_TRACE_SettingDumpStatelessOperExpirMs(uniqueId, encoded_arg_string, arg2)\
tracepoint(CLOG_SETTINGS_C, SettingDumpStatelessOperExpirMs , arg2);\

#endif




#ifndef _clog_3_ARGS_TRACE_SettingCongestionControlAlgorithm
#define _clog_3_ARGS_TRACE_SettingCongestionControlAlgorithm(uniqueId, encoded_arg_string, arg2)\
tracepoint(CLOG_SETTINGS_C, SettingCongestionControlAlgorithm , arg2);\

#endif




#ifndef _clog_3_ARGS_TRACE_SettingDestCidUpdateIdleTimeoutMs
#define _clog_3_ARGS_TRACE_SettingDestCidUpdateIdleTimeoutMs(uniqueId, encoded_arg_string, arg2)\
tracepoint(CLOG_SETTINGS_C, SettingDestCidUpdateIdleTimeoutMs , arg2);\

#endif




#ifndef _clog_3_ARGS_TRACE_SettingGreaseQuicBitEnabled
#define _clog_3_ARGS_TRACE_SettingGreaseQuicBitEnabled(uniqueId, encoded_arg_string, arg2)\
tracepoint(CLOG_SETTINGS_C, SettingGreaseQuicBitEnabled , arg2);\

#endif




#ifndef _clog_3_ARGS_TRACE_SettingEcnEnabled
#define _clog_3_ARGS_TRACE_SettingEcnEnabled(uniqueId, encoded_arg_string, arg2)\
tracepoint(CLOG_SETTINGS_C, SettingEcnEnabled , arg2);\

#endif




#ifndef _clog_3_ARGS_TRACE_SettingHyStartEnabled
#define _clog_3_ARGS_TRACE_SettingHyStartEnabled(uniqueId, encoded_arg_string, arg2)\
tracepoint(CLOG_SETTINGS_C, SettingHyStartEnabled , arg2);\

#endif




#ifndef _clog_3_ARGS_TRACE_SettingEncryptionOffloadAllowed
#define _clog_3_ARGS_TRACE_SettingEncryptionOffloadAllowed(uniqueId, encoded_arg_string, arg2)\
tracepoint(CLOG_SETTINGS_C, SettingEncryptionOffloadAllowed , arg2);\

#endif




#ifndef _clog_3_ARGS_TRACE_SettingReliableResetEnabled
#define _clog_3_ARGS_TRACE_SettingReliableResetEnabled(uniqueId, encoded_arg_string, arg2)\
tracepoint(CLOG_SETTINGS_C, SettingReliableResetEnabled , arg2);\

#endif




#ifndef _clog_3_ARGS_TRACE_SettingXdpEnabled
#define _clog_3_ARGS_TRACE_SettingXdpEnabled(uniqueId, encoded_arg_string, arg2)\
tracepoint(CLOG_SETTINGS_C, SettingXdpEnabled , arg2);\

#endif




#ifndef _clog_3_ARGS_TRACE_SettingQTIPEnabled
#define _clog_3_ARGS_TRACE_SettingQTIPEnabled(uniqueId, encoded_arg_string, arg2)\
tracepoint(CLOG_SETTINGS_C, SettingQTIPEnabled , arg2);\

#endif




#ifndef _clog_3_ARGS_TRACE_SettingOneWayDelayEnabled
#define _clog_3_ARGS_TRACE_SettingOneWayDelayEnabled(uniqueId, encoded_arg_string, arg2)\
tracepoint(CLOG_SETTINGS_C, SettingOneWayDelayEnabled , arg2);\

#endif




#ifndef _clog_3_ARGS_TRACE_SettingNetStatsEventEnabled
#define _clog_3_ARGS_TRACE_SettingNetStatsEventEnabled(uniqueId, encoded_arg_string, arg2)\
tracepoint(CLOG_SETTINGS_C, SettingNetStatsEventEnabled , arg2);\

#endif




#ifndef _clog_3_ARGS_TRACE_SettingsStreamMultiReceiveEnabled
#define _clog_3_ARGS_TRACE_SettingsStreamMultiReceiveEnabled(uniqueId, encoded_arg_string, arg2)\
tracepoint(CLOG_SETTINGS_C, SettingsStreamMultiReceiveEnabled , arg2);\

#endif




#ifndef _clog_3_ARGS_TRACE_SettingDumpLFixedServerID
#define _clog_3_ARGS_TRACE_SettingDumpLFixedServerID(uniqueId, encoded_arg_string, arg2)\
tracepoint(CLOG_SETTINGS_C, SettingDumpLFixedServerID , arg2);\

#endif




#ifndef _clog_3_ARGS_TRACE_SettingDumpStreamRecvBufferDefault
#define _clog_3_ARGS_TRACE_SettingDumpStreamRecvBufferDefault(uniqueId, encoded_arg_string, arg2)\
tracepoint(CLOG_SETTINGS_C, SettingDumpStreamRecvBufferDefault , arg2);\

#endif




#ifndef _clog_3_ARGS_TRACE_SettingStreamMultiReceiveEnabled
#define _clog_3_ARGS_TRACE_SettingStreamMultiReceiveEnabled(uniqueId, encoded_arg_string, arg2)\
tracepoint(CLOG_SETTINGS_C, SettingStreamMultiReceiveEnabled , arg2);\

#endif




#ifndef _clog_2_ARGS_TRACE_SettingXdpDisabledInMapMode
#define _clog_2_ARGS_TRACE_SettingXdpDisabledInMapMode(uniqueId, encoded_arg_string)\
tracepoint(CLOG_SETTINGS_C, SettingXdpDisabledInMapMode );\

#endif




#ifndef _clog_2_ARGS_TRACE_SettingsOfferedVersionsTooLong
#define _clog_2_ARGS_TRACE_SettingsOfferedVersionsTooLong(uniqueId, encoded_arg_string)\
tracepoint(CLOG_SETTINGS_C, SettingsOfferedVersionsTooLong );\

#endif




#ifndef _clog_4_ARGS_TRACE_SettingsLoadInvalidAcceptableVersion
#define _clog_4_ARGS_TRACE_SettingsLoadInvalidAcceptableVersion(uniqueId, encoded_arg_string, arg2, arg3)\
tracepoint(CLOG_SETTINGS_C, SettingsLoadInvalidAcceptableVersion , arg2, arg3);\

#endif




#ifndef _clog_4_ARGS_TRACE_SettingsLoadInvalidOfferedVersion
#define _clog_4_ARGS_TRACE_SettingsLoadInvalidOfferedVersion(uniqueId, encoded_arg_string, arg2, arg3)\
tracepoint(CLOG_SETTINGS_C, SettingsLoadInvalidOfferedVersion , arg2, arg3);\

#endif




#ifndef _clog_4_ARGS_TRACE_SettingsLoadInvalidFullyDeployedVersion
#define _clog_4_ARGS_TRACE_SettingsLoadInvalidFullyDeployedVersion(uniqueId, encoded_arg_string, arg2, arg3)\
tracepoint(CLOG_SETTINGS_C, SettingsLoadInvalidFullyDeployedVersion , arg2, arg3);\

#endif




#ifndef _clog_4_ARGS_TRACE_SettingsInvalidAcceptableVersion
#define _clog_4_ARGS_TRACE_SettingsInvalidAcceptableVersion(uniqueId, encoded_arg_string, arg2, arg3)\
tracepoint(CLOG_SETTINGS_C, SettingsInvalidAcceptableVersion , arg2, arg3);\

#endif




#ifndef _clog_4_ARGS_TRACE_SettingsInvalidOfferedVersion
#define _clog_4_ARGS_TRACE_SettingsInvalidOfferedVersion(uniqueId, encoded_arg_string, arg2, arg3)\
tracepoint(CLOG_SETTINGS_C, SettingsInvalidOfferedVersion , arg2, arg3);\

#endif




#ifndef _clog_4_ARGS_TRACE_SettingsInvalidFullyDeployedVersion
#define _clog_4_ARGS_TRACE_SettingsInvalidFullyDeployedVersion(uniqueId, encoded_arg_string, arg2, arg3)\
tracepoint(CLOG_SETTINGS_C, SettingsInvalidFullyDeployedVersion , arg2, arg3);\

#endif




#ifndef _clog_4_ARGS_TRACE_AllocFailure
#define _clog_4_ARGS_TRACE_AllocFailure(uniqueId, encoded_arg_string, arg2, arg3)\
tracepoint(CLOG_SETTINGS_C, AllocFailure , arg2, arg3);\

#endif




#ifdef __cplusplus
}
#endif
#ifdef CLOG_INLINE_IMPLEMENTATION
#include "quic.clog_settings.c.clog.h.c"
#endif

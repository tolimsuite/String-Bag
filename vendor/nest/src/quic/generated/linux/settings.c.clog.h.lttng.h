


TRACEPOINT_EVENT(CLOG_SETTINGS_C, SettingDumpSendBufferingEnabled,
    TP_ARGS(
        unsigned char, arg2),
    TP_FIELDS(
        ctf_integer(unsigned char, arg2, arg2)
    )
)



TRACEPOINT_EVENT(CLOG_SETTINGS_C, SettingDumpPacingEnabled,
    TP_ARGS(
        unsigned char, arg2),
    TP_FIELDS(
        ctf_integer(unsigned char, arg2, arg2)
    )
)



TRACEPOINT_EVENT(CLOG_SETTINGS_C, SettingDumpMigrationEnabled,
    TP_ARGS(
        unsigned char, arg2),
    TP_FIELDS(
        ctf_integer(unsigned char, arg2, arg2)
    )
)



TRACEPOINT_EVENT(CLOG_SETTINGS_C, SettingDumpDatagramReceiveEnabled,
    TP_ARGS(
        unsigned char, arg2),
    TP_FIELDS(
        ctf_integer(unsigned char, arg2, arg2)
    )
)



TRACEPOINT_EVENT(CLOG_SETTINGS_C, SettingDumpMaxOperationsPerDrain,
    TP_ARGS(
        unsigned char, arg2),
    TP_FIELDS(
        ctf_integer(unsigned char, arg2, arg2)
    )
)



TRACEPOINT_EVENT(CLOG_SETTINGS_C, SettingDumpRetryMemoryLimit,
    TP_ARGS(
        unsigned short, arg2),
    TP_FIELDS(
        ctf_integer(unsigned short, arg2, arg2)
    )
)



TRACEPOINT_EVENT(CLOG_SETTINGS_C, SettingDumpLoadBalancingMode,
    TP_ARGS(
        unsigned short, arg2),
    TP_FIELDS(
        ctf_integer(unsigned short, arg2, arg2)
    )
)



TRACEPOINT_EVENT(CLOG_SETTINGS_C, SettingDumpFixedServerID,
    TP_ARGS(
        unsigned int, arg2),
    TP_FIELDS(
        ctf_integer(unsigned int, arg2, arg2)
    )
)



TRACEPOINT_EVENT(CLOG_SETTINGS_C, SettingDumpMaxStatelessOperations,
    TP_ARGS(
        unsigned int, arg2),
    TP_FIELDS(
        ctf_integer(unsigned int, arg2, arg2)
    )
)



TRACEPOINT_EVENT(CLOG_SETTINGS_C, SettingDumpMaxWorkerQueueDelayUs,
    TP_ARGS(
        unsigned int, arg2),
    TP_FIELDS(
        ctf_integer(unsigned int, arg2, arg2)
    )
)



TRACEPOINT_EVENT(CLOG_SETTINGS_C, SettingDumpInitialWindowPackets,
    TP_ARGS(
        unsigned int, arg2),
    TP_FIELDS(
        ctf_integer(unsigned int, arg2, arg2)
    )
)



TRACEPOINT_EVENT(CLOG_SETTINGS_C, SettingDumpSendIdleTimeoutMs,
    TP_ARGS(
        unsigned int, arg2),
    TP_FIELDS(
        ctf_integer(unsigned int, arg2, arg2)
    )
)



TRACEPOINT_EVENT(CLOG_SETTINGS_C, SettingDumpInitialRttMs,
    TP_ARGS(
        unsigned int, arg2),
    TP_FIELDS(
        ctf_integer(unsigned int, arg2, arg2)
    )
)



TRACEPOINT_EVENT(CLOG_SETTINGS_C, SettingDumpMaxAckDelayMs,
    TP_ARGS(
        unsigned int, arg2),
    TP_FIELDS(
        ctf_integer(unsigned int, arg2, arg2)
    )
)



TRACEPOINT_EVENT(CLOG_SETTINGS_C, SettingDumpDisconnectTimeoutMs,
    TP_ARGS(
        unsigned int, arg2),
    TP_FIELDS(
        ctf_integer(unsigned int, arg2, arg2)
    )
)



TRACEPOINT_EVENT(CLOG_SETTINGS_C, SettingDumpKeepAliveIntervalMs,
    TP_ARGS(
        unsigned int, arg2),
    TP_FIELDS(
        ctf_integer(unsigned int, arg2, arg2)
    )
)



TRACEPOINT_EVENT(CLOG_SETTINGS_C, SettingDumpIdleTimeoutMs,
    TP_ARGS(
        unsigned long long, arg2),
    TP_FIELDS(
        ctf_integer(uint64_t, arg2, arg2)
    )
)



TRACEPOINT_EVENT(CLOG_SETTINGS_C, SettingDumpHandshakeIdleTimeoutMs,
    TP_ARGS(
        unsigned long long, arg2),
    TP_FIELDS(
        ctf_integer(uint64_t, arg2, arg2)
    )
)



TRACEPOINT_EVENT(CLOG_SETTINGS_C, SettingDumpBidiStreamCount,
    TP_ARGS(
        unsigned short, arg2),
    TP_FIELDS(
        ctf_integer(unsigned short, arg2, arg2)
    )
)



TRACEPOINT_EVENT(CLOG_SETTINGS_C, SettingDumpUnidiStreamCount,
    TP_ARGS(
        unsigned short, arg2),
    TP_FIELDS(
        ctf_integer(unsigned short, arg2, arg2)
    )
)



TRACEPOINT_EVENT(CLOG_SETTINGS_C, SettingDumpTlsClientMaxSendBuffer,
    TP_ARGS(
        unsigned int, arg2),
    TP_FIELDS(
        ctf_integer(unsigned int, arg2, arg2)
    )
)



TRACEPOINT_EVENT(CLOG_SETTINGS_C, SettingDumpTlsServerMaxSendBuffer,
    TP_ARGS(
        unsigned int, arg2),
    TP_FIELDS(
        ctf_integer(unsigned int, arg2, arg2)
    )
)



TRACEPOINT_EVENT(CLOG_SETTINGS_C, SettingDumpStreamRecvWindowDefault,
    TP_ARGS(
        unsigned int, arg2),
    TP_FIELDS(
        ctf_integer(unsigned int, arg2, arg2)
    )
)



TRACEPOINT_EVENT(CLOG_SETTINGS_C, SettingDumpStreamRecvWindowBidiLocalDefault,
    TP_ARGS(
        unsigned int, arg2),
    TP_FIELDS(
        ctf_integer(unsigned int, arg2, arg2)
    )
)



TRACEPOINT_EVENT(CLOG_SETTINGS_C, SettingDumpStreamRecvWindowBidiRemoteDefault,
    TP_ARGS(
        unsigned int, arg2),
    TP_FIELDS(
        ctf_integer(unsigned int, arg2, arg2)
    )
)



TRACEPOINT_EVENT(CLOG_SETTINGS_C, SettingDumpStreamRecvWindowUnidiDefault,
    TP_ARGS(
        unsigned int, arg2),
    TP_FIELDS(
        ctf_integer(unsigned int, arg2, arg2)
    )
)



TRACEPOINT_EVENT(CLOG_SETTINGS_C, SettingDumpConnFlowControlWindow,
    TP_ARGS(
        unsigned int, arg2),
    TP_FIELDS(
        ctf_integer(unsigned int, arg2, arg2)
    )
)



TRACEPOINT_EVENT(CLOG_SETTINGS_C, SettingDumpMaxBytesPerKey,
    TP_ARGS(
        unsigned long long, arg2),
    TP_FIELDS(
        ctf_integer(uint64_t, arg2, arg2)
    )
)



TRACEPOINT_EVENT(CLOG_SETTINGS_C, SettingDumpServerResumptionLevel,
    TP_ARGS(
        unsigned char, arg2),
    TP_FIELDS(
        ctf_integer(unsigned char, arg2, arg2)
    )
)



TRACEPOINT_EVENT(CLOG_SETTINGS_C, SettingDumpVersionNegoExtEnabled,
    TP_ARGS(
        unsigned char, arg2),
    TP_FIELDS(
        ctf_integer(unsigned char, arg2, arg2)
    )
)



TRACEPOINT_EVENT(CLOG_SETTINGS_C, SettingDumpAcceptedVersionsLength,
    TP_ARGS(
        unsigned int, arg2),
    TP_FIELDS(
        ctf_integer(unsigned int, arg2, arg2)
    )
)



TRACEPOINT_EVENT(CLOG_SETTINGS_C, SettingDumpOfferedVersionsLength,
    TP_ARGS(
        unsigned int, arg2),
    TP_FIELDS(
        ctf_integer(unsigned int, arg2, arg2)
    )
)



TRACEPOINT_EVENT(CLOG_SETTINGS_C, SettingDumpAcceptableVersions,
    TP_ARGS(
        unsigned int, arg2,
        unsigned int, arg3),
    TP_FIELDS(
        ctf_integer(unsigned int, arg2, arg2)
        ctf_integer(unsigned int, arg3, arg3)
    )
)



TRACEPOINT_EVENT(CLOG_SETTINGS_C, SettingDumpOfferedVersions,
    TP_ARGS(
        unsigned int, arg2,
        unsigned int, arg3),
    TP_FIELDS(
        ctf_integer(unsigned int, arg2, arg2)
        ctf_integer(unsigned int, arg3, arg3)
    )
)



TRACEPOINT_EVENT(CLOG_SETTINGS_C, SettingDumpFullyDeployedVersions,
    TP_ARGS(
        unsigned int, arg2,
        unsigned int, arg3),
    TP_FIELDS(
        ctf_integer(unsigned int, arg2, arg2)
        ctf_integer(unsigned int, arg3, arg3)
    )
)



TRACEPOINT_EVENT(CLOG_SETTINGS_C, SettingDumpMinimumMtu,
    TP_ARGS(
        unsigned short, arg2),
    TP_FIELDS(
        ctf_integer(unsigned short, arg2, arg2)
    )
)



TRACEPOINT_EVENT(CLOG_SETTINGS_C, SettingDumpMaximumMtu,
    TP_ARGS(
        unsigned short, arg2),
    TP_FIELDS(
        ctf_integer(unsigned short, arg2, arg2)
    )
)



TRACEPOINT_EVENT(CLOG_SETTINGS_C, SettingDumpMtuCompleteTimeout,
    TP_ARGS(
        unsigned long long, arg2),
    TP_FIELDS(
        ctf_integer(uint64_t, arg2, arg2)
    )
)



TRACEPOINT_EVENT(CLOG_SETTINGS_C, SettingDumpMtuMissingProbeCount,
    TP_ARGS(
        unsigned char, arg2),
    TP_FIELDS(
        ctf_integer(unsigned char, arg2, arg2)
    )
)



TRACEPOINT_EVENT(CLOG_SETTINGS_C, SettingDumpMaxBindingStatelessOper,
    TP_ARGS(
        unsigned short, arg2),
    TP_FIELDS(
        ctf_integer(unsigned short, arg2, arg2)
    )
)



TRACEPOINT_EVENT(CLOG_SETTINGS_C, SettingDumpStatelessOperExpirMs,
    TP_ARGS(
        unsigned short, arg2),
    TP_FIELDS(
        ctf_integer(unsigned short, arg2, arg2)
    )
)



TRACEPOINT_EVENT(CLOG_SETTINGS_C, SettingCongestionControlAlgorithm,
    TP_ARGS(
        unsigned short, arg2),
    TP_FIELDS(
        ctf_integer(unsigned short, arg2, arg2)
    )
)



TRACEPOINT_EVENT(CLOG_SETTINGS_C, SettingDestCidUpdateIdleTimeoutMs,
    TP_ARGS(
        unsigned int, arg2),
    TP_FIELDS(
        ctf_integer(unsigned int, arg2, arg2)
    )
)



TRACEPOINT_EVENT(CLOG_SETTINGS_C, SettingGreaseQuicBitEnabled,
    TP_ARGS(
        unsigned char, arg2),
    TP_FIELDS(
        ctf_integer(unsigned char, arg2, arg2)
    )
)



TRACEPOINT_EVENT(CLOG_SETTINGS_C, SettingEcnEnabled,
    TP_ARGS(
        unsigned char, arg2),
    TP_FIELDS(
        ctf_integer(unsigned char, arg2, arg2)
    )
)



TRACEPOINT_EVENT(CLOG_SETTINGS_C, SettingHyStartEnabled,
    TP_ARGS(
        unsigned char, arg2),
    TP_FIELDS(
        ctf_integer(unsigned char, arg2, arg2)
    )
)



TRACEPOINT_EVENT(CLOG_SETTINGS_C, SettingEncryptionOffloadAllowed,
    TP_ARGS(
        unsigned char, arg2),
    TP_FIELDS(
        ctf_integer(unsigned char, arg2, arg2)
    )
)



TRACEPOINT_EVENT(CLOG_SETTINGS_C, SettingReliableResetEnabled,
    TP_ARGS(
        unsigned char, arg2),
    TP_FIELDS(
        ctf_integer(unsigned char, arg2, arg2)
    )
)



TRACEPOINT_EVENT(CLOG_SETTINGS_C, SettingXdpEnabled,
    TP_ARGS(
        unsigned char, arg2),
    TP_FIELDS(
        ctf_integer(unsigned char, arg2, arg2)
    )
)



TRACEPOINT_EVENT(CLOG_SETTINGS_C, SettingQTIPEnabled,
    TP_ARGS(
        unsigned char, arg2),
    TP_FIELDS(
        ctf_integer(unsigned char, arg2, arg2)
    )
)



TRACEPOINT_EVENT(CLOG_SETTINGS_C, SettingOneWayDelayEnabled,
    TP_ARGS(
        unsigned char, arg2),
    TP_FIELDS(
        ctf_integer(unsigned char, arg2, arg2)
    )
)



TRACEPOINT_EVENT(CLOG_SETTINGS_C, SettingNetStatsEventEnabled,
    TP_ARGS(
        unsigned char, arg2),
    TP_FIELDS(
        ctf_integer(unsigned char, arg2, arg2)
    )
)



TRACEPOINT_EVENT(CLOG_SETTINGS_C, SettingsStreamMultiReceiveEnabled,
    TP_ARGS(
        unsigned char, arg2),
    TP_FIELDS(
        ctf_integer(unsigned char, arg2, arg2)
    )
)



TRACEPOINT_EVENT(CLOG_SETTINGS_C, SettingDumpLFixedServerID,
    TP_ARGS(
        unsigned int, arg2),
    TP_FIELDS(
        ctf_integer(unsigned int, arg2, arg2)
    )
)



TRACEPOINT_EVENT(CLOG_SETTINGS_C, SettingDumpStreamRecvBufferDefault,
    TP_ARGS(
        unsigned int, arg2),
    TP_FIELDS(
        ctf_integer(unsigned int, arg2, arg2)
    )
)



TRACEPOINT_EVENT(CLOG_SETTINGS_C, SettingStreamMultiReceiveEnabled,
    TP_ARGS(
        unsigned char, arg2),
    TP_FIELDS(
        ctf_integer(unsigned char, arg2, arg2)
    )
)



TRACEPOINT_EVENT(CLOG_SETTINGS_C, SettingXdpDisabledInMapMode,
    TP_ARGS(
),
    TP_FIELDS(
    )
)



TRACEPOINT_EVENT(CLOG_SETTINGS_C, SettingsOfferedVersionsTooLong,
    TP_ARGS(
),
    TP_FIELDS(
    )
)



TRACEPOINT_EVENT(CLOG_SETTINGS_C, SettingsLoadInvalidAcceptableVersion,
    TP_ARGS(
        unsigned int, arg2,
        int, arg3),
    TP_FIELDS(
        ctf_integer(unsigned int, arg2, arg2)
        ctf_integer(int, arg3, arg3)
    )
)



TRACEPOINT_EVENT(CLOG_SETTINGS_C, SettingsLoadInvalidOfferedVersion,
    TP_ARGS(
        unsigned int, arg2,
        int, arg3),
    TP_FIELDS(
        ctf_integer(unsigned int, arg2, arg2)
        ctf_integer(int, arg3, arg3)
    )
)



TRACEPOINT_EVENT(CLOG_SETTINGS_C, SettingsLoadInvalidFullyDeployedVersion,
    TP_ARGS(
        unsigned int, arg2,
        int, arg3),
    TP_FIELDS(
        ctf_integer(unsigned int, arg2, arg2)
        ctf_integer(int, arg3, arg3)
    )
)



TRACEPOINT_EVENT(CLOG_SETTINGS_C, SettingsInvalidAcceptableVersion,
    TP_ARGS(
        unsigned int, arg2,
        int, arg3),
    TP_FIELDS(
        ctf_integer(unsigned int, arg2, arg2)
        ctf_integer(int, arg3, arg3)
    )
)



TRACEPOINT_EVENT(CLOG_SETTINGS_C, SettingsInvalidOfferedVersion,
    TP_ARGS(
        unsigned int, arg2,
        int, arg3),
    TP_FIELDS(
        ctf_integer(unsigned int, arg2, arg2)
        ctf_integer(int, arg3, arg3)
    )
)



TRACEPOINT_EVENT(CLOG_SETTINGS_C, SettingsInvalidFullyDeployedVersion,
    TP_ARGS(
        unsigned int, arg2,
        int, arg3),
    TP_FIELDS(
        ctf_integer(unsigned int, arg2, arg2)
        ctf_integer(int, arg3, arg3)
    )
)



TRACEPOINT_EVENT(CLOG_SETTINGS_C, AllocFailure,
    TP_ARGS(
        const char *, arg2,
        unsigned long long, arg3),
    TP_FIELDS(
        ctf_string(arg2, arg2)
        ctf_integer(uint64_t, arg3, arg3)
    )
)

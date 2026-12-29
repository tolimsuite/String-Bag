export default {
  'pages.tools.badge': '{count} tools',
  'pages.tools.lead':
    'Invoke local String-Bag kernel and network engine diagnostics, algorithms, QoS, data, and transport capabilities. Everything runs on this machine.',
  'pages.tools.tabsLabel': 'Tool categories',
  'pages.tools.run': 'Run',
  'pages.tools.running': 'Running…',
  'pages.tools.offline': 'Browser preview mode: tools are only available in the Tauri desktop app.',
  'pages.tools.offlineNotice':
    'Browser preview mode: these tool calls require the Tauri desktop app.',
  'pages.tools.copyJson': 'Copy JSON',
  'pages.tools.copyResult': 'Copy result',
  'pages.tools.copied': 'Copied',
  'pages.tools.copyFailed': 'Copy failed',

  'pages.tools.result.title': 'Result',
  'pages.tools.result.empty': 'Run the tool to see its result here',
  'pages.tools.result.loading': 'Running…',
  'pages.tools.result.failed': 'Execution failed',
  'pages.tools.result.none': 'No result',

  'pages.tools.category.diagnostics': 'Diagnostics',
  'pages.tools.category.diagnosticsDesc':
    'Probe TCP reachability, connect latency, and loopback throughput; inspect the default gateway and target resolution.',
  'pages.tools.category.vendor': 'Kernel',
  'pages.tools.category.vendorDesc':
    'Inspect and self-check nest, trochilus, queen, and related kernel components.',
  'pages.tools.category.network': 'Network',
  'pages.tools.category.networkDesc':
    'Build HTTP requests and inspect client config, pool, cache, dialing, and TLS details.',
  'pages.tools.category.algorithm': 'Algorithms',
  'pages.tools.category.algorithmDesc':
    'Exercise Hive-RTT, Hive-BW, HiveCC, DRR, buffer pool, and telemetry implementations.',
  'pages.tools.category.qos': 'QoS',
  'pages.tools.category.qosDesc':
    'Exercise token-bucket pacing, shared pacing, priority queues, and adaptive pacing.',
  'pages.tools.category.data': 'Data',
  'pages.tools.category.dataDesc':
    'Exercise compression round trips, singleflight coalescing, and TTL caching.',
  'pages.tools.category.transport': 'Transport',
  'pages.tools.category.transportDesc':
    'Exercise KCP session echo and TCP socket option presets.',
  'pages.tools.category.count': '{count} tools',

  'pages.tools.field.target': 'Target',
  'pages.tools.field.attempts': 'Attempts',
  'pages.tools.field.intervalMs': 'Interval (ms)',
  'pages.tools.field.timeoutMs': 'Timeout (ms)',
  'pages.tools.field.bytes': 'Bytes',
  'pages.tools.field.chunkBytes': 'Chunk size (bytes)',
  'pages.tools.field.addr': 'Address (ip:port)',
  'pages.tools.field.join': 'Join path (optional)',
  'pages.tools.field.url': 'URL',
  'pages.tools.field.host': 'Host',
  'pages.tools.field.port': 'Port',
  'pages.tools.field.count': 'Count',
  'pages.tools.field.scheme': 'Scheme',
  'pages.tools.field.cacheTtlMs': 'Cache TTL (ms)',
  'pages.tools.field.preferIpv6': 'Prefer IPv6',
  'pages.tools.field.input': 'Input',
  'pages.tools.field.payload': 'Payload',
  'pages.tools.field.conv': 'Conversation ID (conv)',
  'pages.tools.field.fast': 'Fast mode',
  'pages.tools.field.preset': 'Socket preset',
  'pages.tools.field.samplesMs': 'RTT samples (ms)',
  'pages.tools.field.bandwidthSamples': 'Bandwidth samples',
  'pages.tools.field.adaptiveSamples': 'Delivery samples',
  'pages.tools.field.initialRate': 'Initial rate (B/s)',
  'pages.tools.field.rate': 'Rate (B/s)',
  'pages.tools.field.burst': 'Burst (bytes)',
  'pages.tools.field.chunk': 'Chunk (bytes)',
  'pages.tools.field.initialBurst': 'Initial burst (bytes)',
  'pages.tools.field.newRate': 'New rate (B/s)',
  'pages.tools.field.newBurst': 'New burst (bytes)',
  'pages.tools.field.workers': 'Workers',
  'pages.tools.field.capacity': 'Capacity',
  'pages.tools.field.ttlMs': 'TTL (ms)',
  'pages.tools.field.data': 'Text to compress',
  'pages.tools.field.algo': 'Algorithm',
  'pages.tools.field.level': 'Level',
  'pages.tools.field.minSize': 'Min size (bytes)',

  'pages.tools.placeholder.headers': 'One header per line, e.g. Accept: application/json',
  'pages.tools.placeholder.url': 'http://127.0.0.1:1420/',
  'pages.tools.placeholder.join': 'next',
  'pages.tools.placeholder.body': 'Request body…',
  'pages.tools.placeholder.timeout': 'Default 30000',
  'pages.tools.placeholder.samplesMs': 'e.g. 100, 120, 110',
  'pages.tools.placeholder.bandwidthSamples': 'One per line, e.g. 100000,100',
  'pages.tools.placeholder.adaptiveSamples': 'One per line, e.g. 100000,100,10,false',

  'pages.tools.hint.samplesMs': 'Separate non-negative numbers with commas, spaces, or newlines.',
  'pages.tools.hint.bandwidthSamples': 'One per line: bytes,intervalMs (non-negative integers).',
  'pages.tools.hint.adaptiveSamples':
    'One per line: deliveredBytes,intervalMs,rttMs,lost; lost is optional and defaults to false.',
  'pages.tools.hint.conv': 'Decimal integer, default 287454020 (0x11223344).',

  'pages.tools.option.gzip': 'gzip',
  'pages.tools.option.deflate': 'deflate',
  'pages.tools.option.schemeHttp': 'http',
  'pages.tools.option.schemeHttps': 'https',
  'pages.tools.option.socketDefault': 'default · Default',
  'pages.tools.option.socketLowLatency': 'low_latency · Low latency',
  'pages.tools.option.socketThroughput': 'throughput · Throughput',
  'pages.tools.option.socketCustom': 'custom · Custom',

  'pages.tools.error.fieldRequired': '{field} is required',
  'pages.tools.error.rtt':
    'Enter valid RTT samples (non-negative numbers separated by commas or spaces)',
  'pages.tools.error.rttValue': 'Invalid RTT sample: {value}',
  'pages.tools.error.bandwidthLine':
    'Invalid line {line}; expected bytes,intervalMs as non-negative integers',
  'pages.tools.error.adaptiveLine':
    'Invalid line {line}; expected deliveredBytes,intervalMs,rttMs,lost',
  'pages.tools.error.headersLine': 'Invalid header on line {line}; expected Name: Value',
  'pages.tools.error.samplesRequired': 'Enter at least one sample',
  'pages.tools.error.urlRequired': 'Enter a request URL',

  'pages.tools.http.title': 'HTTP request builder',
  'pages.tools.http.desc':
    'Compose method, URL, headers, body, and timeout, or use quick http_get / http_post / http_head calls.',
  'pages.tools.http.method': 'Method',
  'pages.tools.http.url': 'Request URL',
  'pages.tools.http.timeout': 'Timeout (ms, optional)',
  'pages.tools.http.send': 'Send request',
  'pages.tools.http.sending': 'Sending…',
  'pages.tools.http.headers': 'Headers',
  'pages.tools.http.headersHint': 'One Name: Value per line; blank lines are ignored.',
  'pages.tools.http.body': 'Body',
  'pages.tools.http.bodyHint': 'Body is sent for POST / PUT / PATCH only.',
  'pages.tools.http.quick': 'Quick calls',
  'pages.tools.http.quickHint':
    'Call http_get / http_post / http_head directly (POST uses the current body; GET and POST use the current headers).',
  'pages.tools.http.response': 'Response',
  'pages.tools.http.empty': 'Enter a URL and send a request to see the response here',
  'pages.tools.http.loading': 'Sending request…',
  'pages.tools.http.failed': 'Request failed',
  'pages.tools.http.finalUrl': 'Final URL',
  'pages.tools.http.elapsed': 'Elapsed',
  'pages.tools.http.flags': 'Flags',
  'pages.tools.http.flagCache': 'From cache',
  'pages.tools.http.flagCoalesced': 'Coalesced',
  'pages.tools.http.flagReused': 'Reused connection',
  'pages.tools.http.flagCompressed': 'Decompressed',
  'pages.tools.http.responseHeaders': 'Response headers ({count})',
  'pages.tools.http.noHeaders': 'No headers',
  'pages.tools.http.responseBody': 'Response body ({size})',
  'pages.tools.http.emptyBody': 'Empty body',
  'pages.tools.http.binaryBody': 'Binary content detected; showing hex preview',
  'pages.tools.http.truncated': 'Large body: showing first {shown} of {total}',
  'pages.tools.http.copyResponse': 'Copy response',
  'pages.tools.http.copyJson': 'Copy JSON',

  'pages.tools.probe.success': 'Success / attempts',
  'pages.tools.probe.failures': '{count} failed',
  'pages.tools.probe.loss': 'Loss rate',
  'pages.tools.probe.avg': 'Avg latency',
  'pages.tools.probe.jitter': 'Jitter',
  'pages.tools.probe.target': 'Target',
  'pages.tools.probe.resolved': 'Resolved',
  'pages.tools.probe.samples': 'Samples ({count} succeeded)',
  'pages.tools.probe.noSamples': 'No successful samples',
  'pages.tools.probe.min': 'Min',
  'pages.tools.probe.max': 'Max',
  'pages.tools.probe.p50': 'P50',
  'pages.tools.probe.p90': 'P90',
  'pages.tools.probe.p99': 'P99',

  'pages.tools.throughput.rate': 'Throughput',
  'pages.tools.throughput.elapsed': 'Elapsed',
  'pages.tools.throughput.connect': 'Connect',
  'pages.tools.throughput.bytes': 'Transferred',
  'pages.tools.throughput.chunk': 'Chunk {value}',

  'pages.tools.latency.label': 'TCP connect latency',

  'pages.tools.versions.nest': 'nest',
  'pages.tools.versions.nestKcp': 'nest · KCP',
  'pages.tools.versions.nestMsquic': 'nest · msquic',
  'pages.tools.versions.nestNetfast': 'nest · netfast',
  'pages.tools.versions.trochilus': 'trochilus',
  'pages.tools.versions.brynet': 'brynet',
  'pages.tools.versions.xtcp': 'xtcp',
  'pages.tools.versions.queen': 'queen',
  'pages.tools.versions.kcpImpl': 'KCP impl',
  'pages.tools.versions.msquicImpl': 'msquic impl',
  'pages.tools.versions.netfastImpl': 'netfast impl',

  'pages.tools.selfCheck.allPassed': 'All checks passed ({passed}/{total})',
  'pages.tools.selfCheck.failed': 'Some checks failed ({passed}/{total})',
  'pages.tools.selfCheck.checksTitle': 'Checks',
  'pages.tools.selfCheck.nestKcp': 'nest KCP round trip',
  'pages.tools.selfCheck.nestMsquic': 'nest msquic self-test',
  'pages.tools.selfCheck.nestNetfast': 'nest netfast self-test',
  'pages.tools.selfCheck.trochilusEcho': 'trochilus echo round trip',
  'pages.tools.selfCheck.trochilusXtcp': 'trochilus XTCP self-test',
  'pages.tools.selfCheck.queenCongestion': 'queen congestion growth',
  'pages.tools.selfCheck.queenKcp': 'queen KCP core available',
  'pages.tools.selfCheck.queenTransport': 'queen transport compiled',
  'pages.tools.selfCheck.queenQuic': 'queen QUIC modules compiled',
  'pages.tools.selfCheck.nestVersion': 'nest version',
  'pages.tools.selfCheck.trochilusVersion': 'trochilus version',
  'pages.tools.selfCheck.queenVersion': 'queen version',
  'pages.tools.selfCheck.toeplitzHash': 'msquic Toeplitz hash',
  'pages.tools.selfCheck.netfastHash': 'netfast hash',

  'pages.tools.selfTest.passed': 'Self-test passed',
  'pages.tools.selfTest.failed': 'Self-test failed',

  'pages.tools.toggle.on': 'On',
  'pages.tools.toggle.off': 'Off',

  'pages.tools.socket.nodelay': 'TCP_NODELAY',
  'pages.tools.socket.keepalive': 'Keepalive',
  'pages.tools.socket.recvBuffer': 'Receive buffer',
  'pages.tools.socket.sendBuffer': 'Send buffer',
  'pages.tools.socket.ttl': 'TTL',
  'pages.tools.socket.localAddr': 'Local address',
  'pages.tools.socket.peerAddr': 'Peer address',

  'pages.tools.kcp.passed': 'Echo matched',
  'pages.tools.kcp.failed': 'Echo mismatch',
  'pages.tools.kcp.echoed': 'Echoed payload',
  'pages.tools.kcp.conv': 'Conversation',
  'pages.tools.kcp.mode': 'Mode',
  'pages.tools.kcp.fast': 'Fast mode',
  'pages.tools.kcp.normal': 'Normal mode',
  'pages.tools.kcp.payloadLen': 'Payload / received',
  'pages.tools.kcp.rounds': 'Rounds',
  'pages.tools.kcp.mtu': 'MTU',
  'pages.tools.kcp.window': 'Send / receive window',
  'pages.tools.kcp.nodelayInterval': 'nodelay interval',
  'pages.tools.kcp.nestVersion': 'nest version',
  'pages.tools.kcp.kcpImpl': 'KCP impl',
  'pages.tools.kcp.queenVersion': 'queen version',

  'pages.tools.compression.input': 'Input size',
  'pages.tools.compression.output': 'Compressed',
  'pages.tools.compression.ratioSub': 'Ratio {value}',
  'pages.tools.compression.roundtrip': 'Round trip',
  'pages.tools.compression.ok': 'Passed',
  'pages.tools.compression.bad': 'Failed',
  'pages.tools.compression.algo': 'Algorithm',
  'pages.tools.compression.acceptEncoding': 'Accept-Encoding',
  'pages.tools.compression.smallerLen': 'Length with minSize',
  'pages.tools.compression.smallerOk': 'Round trip with minSize',

  'pages.tools.tcpProbe.title': 'TCP probe',
  'pages.tools.tcpProbe.desc':
    'Probe a target with repeated TCP connects and measure success, loss rate, jitter, and latency percentiles.',
  'pages.tools.loopbackThroughput.title': 'Loopback throughput',
  'pages.tools.loopbackThroughput.desc':
    'Transfer a payload over a local loopback connection and measure throughput, elapsed time, and connect latency.',
  'pages.tools.defaultGateway.title': 'Default gateway',
  'pages.tools.defaultGateway.desc': 'Read the current system default gateway address.',
  'pages.tools.resolveTarget.title': 'Resolve target',
  'pages.tools.resolveTarget.desc':
    'Resolve a hostname or address into all available socket addresses.',
  'pages.tools.connectLatency.title': 'Connect latency',
  'pages.tools.connectLatency.desc':
    'Measure the time to establish a TCP connection to a socket address.',
  'pages.tools.vendorVersions.title': 'Vendor versions',
  'pages.tools.vendorVersions.desc':
    'List version info for hive-side nest, trochilus, queen, and related components.',
  'pages.tools.vendorLinkedVersions.title': 'Linked versions',
  'pages.tools.vendorLinkedVersions.desc':
    'Read the vendor versions actually linked into connectx.',
  'pages.tools.vendorSelfCheck.title': 'Vendor self-check',
  'pages.tools.vendorSelfCheck.desc':
    'Verify nest, trochilus, and queen round trips, congestion control, KCP, and QUIC modules.',
  'pages.tools.nestVersions.title': 'Nest versions',
  'pages.tools.nestVersions.desc':
    'Inspect nest along with its embedded KCP, msquic, and netfast implementation versions.',
  'pages.tools.nestExtended.title': 'Nest extended',
  'pages.tools.nestExtended.desc':
    'Check the msquic and netfast compatibility self-tests and hash outputs.',
  'pages.tools.trochilusXtcp.title': 'Trochilus XTCP',
  'pages.tools.trochilusXtcp.desc':
    'Inspect the XTCP userspace stack version and run its self-test.',
  'pages.tools.trochilusEcho.title': 'Trochilus echo',
  'pages.tools.trochilusEcho.desc':
    'Send text through the trochilus loopback channel and verify the echoed payload.',
  'pages.tools.queenExtended.title': 'Queen extended',
  'pages.tools.queenExtended.desc':
    'Verify queen KCP IO, Embassy, and the pure-Rust tquic and quiche modules.',
  'pages.tools.queenCongestionAlgorithms.title': 'Congestion algorithms',
  'pages.tools.queenCongestionAlgorithms.desc':
    'List the congestion control algorithm names registered in queen.',
  'pages.tools.queenCongestionDemo.title': 'Congestion window demo',
  'pages.tools.queenCongestionDemo.desc':
    'Simulate ACK growth and loss backoff for each vendored congestion controller.',
  'pages.tools.queenQuicVendors.title': 'Queen QUIC modules',
  'pages.tools.queenQuicVendors.desc':
    'Inspect source, TLS backend, and build status of the tquic, quiche, and msquic modules in queen.',
  'pages.tools.queenKcpDemo.title': 'Queen KCP demo',
  'pages.tools.queenKcpDemo.desc':
    'Send a payload through queen pure-Rust KCP sessions and inspect packet stats.',
  'pages.tools.parseUrl.title': 'URL parser',
  'pages.tools.parseUrl.desc':
    'Parse and normalize a URL, optionally joining a relative reference.',
  'pages.tools.clientConfig.title': 'Client config',
  'pages.tools.clientConfig.desc':
    'Inspect connectx HTTP client timeouts, cache, pool, and TLS settings.',
  'pages.tools.poolStats.title': 'Pool stats',
  'pages.tools.poolStats.desc': 'Inspect pool hit, reuse, creation, and eviction counters.',
  'pages.tools.clearCache.title': 'Clear cache',
  'pages.tools.clearCache.desc':
    'Clear the HTTP response cache and report entry counts before and after.',
  'pages.tools.adaptiveWindowStats.title': 'Adaptive window stats',
  'pages.tools.adaptiveWindowStats.desc':
    'Read CX-AWC concurrency window state, RTT, and success/failure statistics.',
  'pages.tools.metricsSnapshot.title': 'Metrics snapshot',
  'pages.tools.metricsSnapshot.desc':
    'Export client counters and request latency histogram snapshots.',
  'pages.tools.preconnect.title': 'Preconnect',
  'pages.tools.preconnect.desc':
    'Warm the pool with a number of idle connections to a host and port.',
  'pages.tools.resolveHost.title': 'Cached resolver',
  'pages.tools.resolveHost.desc':
    'Compare system and TTL-cached resolution and exercise invalidate and clear.',
  'pages.tools.dialerDemo.title': 'Happy Eyeballs dialer',
  'pages.tools.dialerDemo.desc': 'Resolve a target and connect using interleaved address racing.',
  'pages.tools.tlsInfo.title': 'TLS info',
  'pages.tools.tlsInfo.desc': 'Inspect TLS settings and the ALPN protocol list.',
  'pages.tools.rttEstimate.title': 'RTT estimator',
  'pages.tools.rttEstimate.desc':
    'Feed RTT samples and compute SRTT, RTTVAR, jitter, queue delay, and RTO.',
  'pages.tools.bandwidthEstimate.title': 'Bandwidth estimator',
  'pages.tools.bandwidthEstimate.desc':
    'Feed byte and interval samples to estimate window max bandwidth and verify reset.',
  'pages.tools.adaptiveControlReport.title': 'Adaptive control report',
  'pages.tools.adaptiveControlReport.desc':
    'Feed delivery and loss samples and inspect HiveCC rate, state transitions, and inflight budget.',
  'pages.tools.adaptiveWindowDemo.title': 'Adaptive window demo',
  'pages.tools.adaptiveWindowDemo.desc':
    'Demonstrate CX-AWC window growth on success and backoff on failure.',
  'pages.tools.drrDemo.title': 'DRR fair queue',
  'pages.tools.drrDemo.desc':
    'Demonstrate deficit round-robin scheduling, quantum updates, and flow removal.',
  'pages.tools.bufferPoolDemo.title': 'Buffer pool demo',
  'pages.tools.bufferPoolDemo.desc':
    'Demonstrate buffer acquisition, reuse after drop, and detaching from the pool.',
  'pages.tools.telemetryDemo.title': 'Telemetry demo',
  'pages.tools.telemetryDemo.desc':
    'Demonstrate counters, histograms, latency summaries, and resets.',
  'pages.tools.algorithmSelfTest.title': 'Algorithm self-test',
  'pages.tools.algorithmSelfTest.desc':
    'Run the RTT, bandwidth, HCC, DRR, buffer pool, and telemetry self-tests.',
  'pages.tools.qosPacerDemo.title': 'Token-bucket pacer',
  'pages.tools.qosPacerDemo.desc':
    'Exercise token-bucket acquisition and wait delay with a given rate, burst, and chunk.',
  'pages.tools.qosSharedPacerDemo.title': 'Resizable pacer',
  'pages.tools.qosSharedPacerDemo.desc':
    'Resize SharedPacer rate and burst at runtime and verify invalid rates are rejected.',
  'pages.tools.qosPriorityDemo.title': 'Priority queue',
  'pages.tools.qosPriorityDemo.desc':
    'Demonstrate bounded and unbounded priority queues, timeouts, and close semantics.',
  'pages.tools.qosAdaptivePacerDemo.title': 'Adaptive pacer',
  'pages.tools.qosAdaptivePacerDemo.desc':
    'Drive AdaptivePacer with delivery and loss samples and acquire send credit.',
  'pages.tools.qosSelfTest.title': 'QoS self-test',
  'pages.tools.qosSelfTest.desc':
    'Run pacer, shared pacer, priority queue, and adaptive pacer self-tests.',
  'pages.tools.dataCompress.title': 'Compression round trip',
  'pages.tools.dataCompress.desc':
    'Compress and decompress text with gzip or deflate and verify round trip and ratio.',
  'pages.tools.dataCoalesceDemo.title': 'Singleflight coalescing',
  'pages.tools.dataCoalesceDemo.desc':
    'Have concurrent workers share one key and verify a single execution.',
  'pages.tools.dataCacheDemo.title': 'TTL cache demo',
  'pages.tools.dataCacheDemo.desc':
    'Demonstrate TTL cache hits, expiry, purge, removal, and clearing.',
  'pages.tools.dataSelfTest.title': 'Data self-test',
  'pages.tools.dataSelfTest.desc': 'Run compression, coalescing, and TTL cache self-tests.',
  'pages.tools.kcpEchoDemo.title': 'KCP echo',
  'pages.tools.kcpEchoDemo.desc':
    'Send a payload between two KCP sessions and verify echo, MTU, and window parameters.',
  'pages.tools.socketDemo.title': 'Socket presets',
  'pages.tools.socketDemo.desc':
    'Apply and inspect a TCP socket option preset on a loopback connection.',
};

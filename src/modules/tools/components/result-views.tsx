import { KeyValuePanel, Sparkline, StatTile } from '@/components';
import type { KeyValueItem } from '@/components';
import { useTranslation } from '@/locales';
import type { MessageKey } from '@/locales';
import { formatBytes, formatLatency } from '@/utils';
import { CheckCircleFilled, CloseCircleFilled } from '@ant-design/icons';
import { theme } from 'antd';
import type { ReactElement } from 'react';

import type {
  CompressionReport,
  KcpEchoReport,
  ProbeReport,
  SocketDemoReport,
  ThroughputReport,
  VendorSelfCheck,
} from '../model';
import useStyles from '../style';
import { JsonView } from './json-view';

const VERSION_LABELS: Record<string, MessageKey> = {
  nest: 'pages.tools.versions.nest',
  nest_kcp_impl: 'pages.tools.versions.nestKcp',
  nest_msquic_impl: 'pages.tools.versions.nestMsquic',
  nest_netfast_impl: 'pages.tools.versions.nestNetfast',
  trochilus: 'pages.tools.versions.trochilus',
  brynet: 'pages.tools.versions.brynet',
  xtcp: 'pages.tools.versions.xtcp',
  queen: 'pages.tools.versions.queen',
  kcp_impl: 'pages.tools.versions.kcpImpl',
  msquic_impl: 'pages.tools.versions.msquicImpl',
  netfast_impl: 'pages.tools.versions.netfastImpl',
};

export function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

function isProbeReport(value: unknown): value is ProbeReport {
  return (
    isRecord(value) &&
    Array.isArray(value.samples_ms) &&
    typeof value.attempts === 'number' &&
    isRecord(value.summary)
  );
}

function isThroughputReport(value: unknown): value is ThroughputReport {
  return (
    isRecord(value) &&
    typeof value.mb_per_sec === 'number' &&
    typeof value.elapsed_ms === 'number' &&
    typeof value.bytes === 'number'
  );
}

function isVendorSelfCheck(value: unknown): value is VendorSelfCheck {
  return (
    isRecord(value) &&
    typeof value.nest_kcp_roundtrip_ok === 'boolean' &&
    typeof value.queen_quic_modules_compiled_ok === 'boolean'
  );
}

function isCompressionReport(value: unknown): value is CompressionReport {
  return (
    isRecord(value) &&
    typeof value.input_len === 'number' &&
    typeof value.compressed_len === 'number' &&
    typeof value.roundtrip_ok === 'boolean'
  );
}

function isSocketReport(value: unknown): value is SocketDemoReport {
  return (
    isRecord(value) &&
    typeof value.nodelay === 'boolean' &&
    typeof value.recv_buffer_size === 'number'
  );
}

function isKcpReport(value: unknown): value is KcpEchoReport {
  return (
    isRecord(value) &&
    typeof value.success === 'boolean' &&
    typeof value.echoed === 'string' &&
    typeof value.conv === 'number'
  );
}

export function ProbeView({ report }: { report: ProbeReport }): ReactElement {
  const t = useTranslation();
  const { styles } = useStyles();
  const { token } = theme.useToken();
  const summaryItems: { labelKey: MessageKey; value: number }[] = [
    { labelKey: 'pages.tools.probe.min', value: report.summary.min_ms },
    { labelKey: 'pages.tools.probe.max', value: report.summary.max_ms },
    { labelKey: 'pages.tools.probe.p50', value: report.summary.p50_ms },
    { labelKey: 'pages.tools.probe.p90', value: report.summary.p90_ms },
    { labelKey: 'pages.tools.probe.p99', value: report.summary.p99_ms },
  ];
  const lossPercent = `${(report.loss_rate * 100).toFixed(1)}%`;

  return (
    <div className={styles.resultBody}>
      <div className={styles.statGridWide}>
        <StatTile
          label={t('pages.tools.probe.success')}
          value={`${report.successes}/${report.attempts}`}
          sub={t('pages.tools.probe.failures', { count: report.failures })}
          tone={report.failures === 0 ? 'success' : 'default'}
        />
        <StatTile
          label={t('pages.tools.probe.loss')}
          value={lossPercent}
          tone={report.loss_rate > 0 ? 'danger' : 'success'}
        />
        <StatTile
          label={t('pages.tools.probe.avg')}
          value={formatLatency(report.summary.avg_ms)}
          sub={`${t('pages.tools.probe.p50')} ${formatLatency(report.summary.p50_ms)}`}
          tone="primary"
        />
        <StatTile
          label={t('pages.tools.probe.jitter')}
          value={formatLatency(report.jitter_ms)}
          sub={`${t('pages.tools.probe.p90')} ${formatLatency(report.summary.p90_ms)}`}
        />
      </div>

      <div className={styles.metaRow}>
        <span className={styles.metaItem}>
          <span className={styles.metaLabel}>{t('pages.tools.probe.target')}</span>
          <span className={styles.metaValue}>{report.target}</span>
        </span>
        <span className={styles.metaItem}>
          <span className={styles.metaLabel}>{t('pages.tools.probe.resolved')}</span>
          <span className={styles.metaValue}>{report.resolved_addr ?? '—'}</span>
        </span>
      </div>

      {report.samples_ms.length > 0 ? (
        <div className={styles.samplesWrap}>
          <span className={styles.subLabel}>
            {t('pages.tools.probe.samples', { count: report.samples_ms.length })}
          </span>
          <div className={styles.sampleChips}>
            {report.samples_ms.map((sample, index) => (
              <span key={`${index}-${sample}`} className={styles.sampleChip}>
                {formatLatency(sample)}
              </span>
            ))}
          </div>
          {report.samples_ms.length > 1 && (
            <div className={styles.sparklineBox}>
              <Sparkline data={report.samples_ms} color={token.colorPrimary} />
            </div>
          )}
          <div className={styles.summaryRow}>
            {summaryItems.map((item) => (
              <span key={item.labelKey} className={styles.summaryItem}>
                <span className={styles.summaryLabel}>{t(item.labelKey)}</span>
                <span className={styles.summaryValue}>{formatLatency(item.value)}</span>
              </span>
            ))}
          </div>
        </div>
      ) : (
        <div className={styles.note}>{t('pages.tools.probe.noSamples')}</div>
      )}
    </div>
  );
}

export function ThroughputView({ report }: { report: ThroughputReport }): ReactElement {
  const t = useTranslation();
  const { styles } = useStyles();
  return (
    <div className={styles.statGrid}>
      <StatTile
        label={t('pages.tools.throughput.rate')}
        value={report.mb_per_sec.toFixed(2)}
        sub="MB/s"
        tone="primary"
      />
      <StatTile
        label={t('pages.tools.throughput.elapsed')}
        value={formatLatency(report.elapsed_ms)}
      />
      <StatTile
        label={t('pages.tools.throughput.connect')}
        value={formatLatency(report.connect_ms)}
      />
      <StatTile
        label={t('pages.tools.throughput.bytes')}
        value={formatBytes(report.bytes)}
        sub={t('pages.tools.throughput.chunk', { value: formatBytes(report.chunk_bytes) })}
      />
    </div>
  );
}

export function LatencyView({ value }: { value: number }): ReactElement {
  const t = useTranslation();
  return (
    <StatTile
      label={t('pages.tools.latency.label')}
      value={formatLatency(value)}
      tone="primary"
    />
  );
}

export function VersionsView({ value }: { value: Record<string, unknown> }): ReactElement {
  const t = useTranslation();
  const { styles } = useStyles();
  const items: KeyValueItem[] = Object.entries(value)
    .filter(([, item]) => typeof item === 'string')
    .map(([key, item]) => {
      const labelKey = VERSION_LABELS[key];
      return {
        label: labelKey ? t(labelKey) : key,
        value: String(item),
        wrap: true,
      };
    });
  if (items.length === 0) {
    return <JsonView value={value} />;
  }
  return <KeyValuePanel className={styles.kvPanel} items={items} />;
}

const SELF_CHECK_KEYS: { key: keyof VendorSelfCheck; labelKey: MessageKey }[] = [
  { key: 'nest_kcp_roundtrip_ok', labelKey: 'pages.tools.selfCheck.nestKcp' },
  { key: 'nest_msquic_self_test_ok', labelKey: 'pages.tools.selfCheck.nestMsquic' },
  { key: 'nest_netfast_self_test_ok', labelKey: 'pages.tools.selfCheck.nestNetfast' },
  { key: 'trochilus_echo_roundtrip_ok', labelKey: 'pages.tools.selfCheck.trochilusEcho' },
  { key: 'trochilus_xtcp_self_test_ok', labelKey: 'pages.tools.selfCheck.trochilusXtcp' },
  { key: 'queen_congestion_growth_ok', labelKey: 'pages.tools.selfCheck.queenCongestion' },
  { key: 'queen_kcp_core_available', labelKey: 'pages.tools.selfCheck.queenKcp' },
  { key: 'queen_transport_compiled_ok', labelKey: 'pages.tools.selfCheck.queenTransport' },
  { key: 'queen_quic_modules_compiled_ok', labelKey: 'pages.tools.selfCheck.queenQuic' },
];

function formatHash(value: number): string {
  const unsigned = value >>> 0;
  return `0x${unsigned.toString(16).padStart(8, '0')} (${unsigned})`;
}

export function SelfCheckView({ report }: { report: VendorSelfCheck }): ReactElement {
  const t = useTranslation();
  const { styles, cx } = useStyles();
  const passed = SELF_CHECK_KEYS.filter((check) => report[check.key] === true).length;
  const allPassed = passed === SELF_CHECK_KEYS.length;
  const items: KeyValueItem[] = [
    {
      label: t('pages.tools.selfCheck.nestVersion'),
      value: report.nest_version,
      wrap: true,
    },
    {
      label: t('pages.tools.selfCheck.trochilusVersion'),
      value: report.trochilus_version,
      wrap: true,
    },
    {
      label: t('pages.tools.selfCheck.queenVersion'),
      value: report.queen_version,
      wrap: true,
    },
    {
      label: t('pages.tools.selfCheck.toeplitzHash'),
      value: formatHash(report.nest_msquic_toeplitz_hash),
      wrap: true,
    },
    {
      label: t('pages.tools.selfCheck.netfastHash'),
      value: formatHash(report.nest_netfast_hash),
      wrap: true,
    },
  ];

  return (
    <div className={styles.resultBody}>
      <div
        className={cx(
          styles.statusBanner,
          allPassed ? styles.statusBannerOk : styles.statusBannerFail,
        )}
      >
        {allPassed ? <CheckCircleFilled /> : <CloseCircleFilled />}
        {t(
          allPassed ? 'pages.tools.selfCheck.allPassed' : 'pages.tools.selfCheck.failed',
          { passed, total: SELF_CHECK_KEYS.length },
        )}
      </div>
      <span className={styles.subLabel}>{t('pages.tools.selfCheck.checksTitle')}</span>
      <div className={styles.checkGrid}>
        {SELF_CHECK_KEYS.map((check) => {
          const ok = report[check.key] === true;
          return (
            <div key={check.key} className={styles.checkItem}>
              {ok ? (
                <CheckCircleFilled className={styles.checkIconOk} />
              ) : (
                <CloseCircleFilled className={styles.checkIconFail} />
              )}
              <span className={styles.checkLabel} title={t(check.labelKey)}>
                {t(check.labelKey)}
              </span>
            </div>
          );
        })}
      </div>
      <KeyValuePanel className={styles.kvPanel} items={items} />
    </div>
  );
}

export function SelfTestView({ value }: { value: unknown }): ReactElement {
  const t = useTranslation();
  const { styles, cx } = useStyles();
  const ready = isRecord(value) && typeof value.ready === 'boolean' ? value.ready : null;
  if (ready === null) {
    return <JsonView value={value} />;
  }
  return (
    <div className={styles.resultBody}>
      <div className={cx(styles.statusBanner, ready ? styles.statusBannerOk : styles.statusBannerFail)}>
        {ready ? <CheckCircleFilled /> : <CloseCircleFilled />}
        {t(ready ? 'pages.tools.selfTest.passed' : 'pages.tools.selfTest.failed')}
      </div>
      <JsonView value={value} />
    </div>
  );
}

export function TagsView({ value }: { value: unknown }): ReactElement {
  const { styles } = useStyles();
  if (!Array.isArray(value)) {
    return <JsonView value={value} />;
  }
  const items = value.filter((item): item is string => typeof item === 'string');
  if (items.length !== value.length) {
    return <JsonView value={value} />;
  }
  if (items.length === 0) {
    return <span className={styles.emptyText}>—</span>;
  }
  return (
    <div className={styles.tagCloud}>
      {items.map((item, index) => (
        <span key={`${index}-${item}`} className={styles.tagChip}>
          {item}
        </span>
      ))}
    </div>
  );
}

export function CompressionView({ report }: { report: CompressionReport }): ReactElement {
  const t = useTranslation();
  const { styles } = useStyles();
  const ratioPercent = `${(report.ratio * 100).toFixed(1)}%`;
  const smallerTone =
    report.smaller_roundtrip_ok === true
      ? 'success'
      : report.smaller_roundtrip_ok === false
        ? 'danger'
        : 'default';
  const items: KeyValueItem[] = [
    {
      label: t('pages.tools.compression.roundtrip'),
      value: t(report.roundtrip_ok ? 'pages.tools.compression.ok' : 'pages.tools.compression.bad'),
      tone: report.roundtrip_ok ? 'success' : 'danger',
    },
    { label: t('pages.tools.compression.algo'), value: report.algo_name },
    {
      label: t('pages.tools.compression.acceptEncoding'),
      value: report.accept_encoding,
      wrap: true,
    },
    {
      label: t('pages.tools.compression.smallerLen'),
      value:
        report.compressed_if_smaller_len === null
          ? '—'
          : formatBytes(report.compressed_if_smaller_len),
    },
    {
      label: t('pages.tools.compression.smallerOk'),
      value:
        report.smaller_roundtrip_ok === null
          ? '—'
          : t(
              report.smaller_roundtrip_ok
                ? 'pages.tools.compression.ok'
                : 'pages.tools.compression.bad',
            ),
      tone: smallerTone,
    },
  ];
  return (
    <div className={styles.resultBody}>
      <div className={styles.statGrid}>
        <StatTile
          label={t('pages.tools.compression.input')}
          value={formatBytes(report.input_len)}
        />
        <StatTile
          label={t('pages.tools.compression.output')}
          value={formatBytes(report.compressed_len)}
          sub={t('pages.tools.compression.ratioSub', { value: ratioPercent })}
          tone="primary"
        />
      </div>
      <KeyValuePanel className={styles.kvPanel} items={items} />
    </div>
  );
}

export function SocketView({ report }: { report: SocketDemoReport }): ReactElement {
  const t = useTranslation();
  const { styles } = useStyles();
  const boolText = (flag: boolean) =>
    t(flag ? 'pages.tools.toggle.on' : 'pages.tools.toggle.off');
  const items: KeyValueItem[] = [
    {
      label: t('pages.tools.socket.nodelay'),
      value: boolText(report.nodelay),
      tone: report.nodelay ? 'success' : 'default',
    },
    {
      label: t('pages.tools.socket.keepalive'),
      value: boolText(report.keepalive),
      tone: report.keepalive ? 'success' : 'default',
    },
    {
      label: t('pages.tools.socket.recvBuffer'),
      value: `${formatBytes(report.recv_buffer_size)} (${report.recv_buffer_size})`,
    },
    {
      label: t('pages.tools.socket.sendBuffer'),
      value: `${formatBytes(report.send_buffer_size)} (${report.send_buffer_size})`,
    },
    { label: t('pages.tools.socket.ttl'), value: String(report.ttl) },
    {
      label: t('pages.tools.socket.localAddr'),
      value: report.local_addr ?? '—',
      wrap: true,
    },
    {
      label: t('pages.tools.socket.peerAddr'),
      value: report.peer_addr ?? '—',
      wrap: true,
    },
  ];
  return <KeyValuePanel className={styles.kvPanel} items={items} />;
}

export function KcpView({ report }: { report: KcpEchoReport }): ReactElement {
  const t = useTranslation();
  const { styles, cx } = useStyles();
  const convHex = `0x${(report.conv >>> 0).toString(16).padStart(8, '0')}`;
  const items: KeyValueItem[] = [
    { label: t('pages.tools.kcp.echoed'), value: report.echoed || '—', wrap: true },
    { label: t('pages.tools.kcp.conv'), value: `${convHex} (${report.conv})` },
    {
      label: t('pages.tools.kcp.mode'),
      value: t(report.fast_mode ? 'pages.tools.kcp.fast' : 'pages.tools.kcp.normal'),
    },
    {
      label: t('pages.tools.kcp.payloadLen'),
      value: `${report.payload_len} / ${report.received_len}`,
    },
    { label: t('pages.tools.kcp.rounds'), value: String(report.rounds) },
    { label: t('pages.tools.kcp.mtu'), value: String(report.mtu) },
    {
      label: t('pages.tools.kcp.window'),
      value: `${report.send_window} / ${report.recv_window}`,
    },
    {
      label: t('pages.tools.kcp.nodelayInterval'),
      value: `${report.nodelay_interval_ms} ms`,
    },
    { label: t('pages.tools.kcp.nestVersion'), value: report.nest_version, wrap: true },
    { label: t('pages.tools.kcp.kcpImpl'), value: report.nest_kcp_impl, wrap: true },
    { label: t('pages.tools.kcp.queenVersion'), value: report.queen_version, wrap: true },
  ];
  return (
    <div className={styles.resultBody}>
      <div
        className={cx(
          styles.statusBanner,
          report.success ? styles.statusBannerOk : styles.statusBannerFail,
        )}
      >
        {report.success ? <CheckCircleFilled /> : <CloseCircleFilled />}
        {t(report.success ? 'pages.tools.kcp.passed' : 'pages.tools.kcp.failed')}
      </div>
      <KeyValuePanel className={styles.kvPanel} items={items} />
    </div>
  );
}

export {
  isCompressionReport,
  isKcpReport,
  isProbeReport,
  isSocketReport,
  isThroughputReport,
  isVendorSelfCheck,
};

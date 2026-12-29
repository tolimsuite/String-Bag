import { SurfaceCard } from '@/components';
import { useTranslation } from '@/locales';
import { formatRate } from '@/utils';
import { LineChartOutlined } from '@ant-design/icons';
import { theme } from 'antd';
import { useId, useMemo, useState } from 'react';
import type { CSSProperties, PointerEvent, ReactElement } from 'react';

import { historyMax, type TrafficSample } from '../model';
import useStyles from '../style';

const VIEW_WIDTH = 800;
const VIEW_HEIGHT = 280;
const PAD_X = 10;
const PAD_TOP = 30;
const PAD_BOTTOM = 26;
const GRID_RATIOS = [0, 0.25, 0.5, 0.75, 1];

function buildLinePath(points: [number, number][]): string {
  if (points.length === 0) {
    return '';
  }
  const [firstX, firstY] = points[0];
  let path = `M ${firstX} ${firstY}`;
  for (let index = 0; index < points.length - 1; index += 1) {
    const [x0, y0] = points[index];
    const [x1, y1] = points[index + 1];
    const middleX = (x0 + x1) / 2;
    path += ` C ${middleX} ${y0}, ${middleX} ${y1}, ${x1} ${y1}`;
  }
  return path;
}

function buildAreaPath(points: [number, number][], line: string, baseline: number): string {
  if (points.length === 0) {
    return '';
  }
  const [firstX] = points[0];
  const [lastX] = points[points.length - 1];
  return `${line} L ${lastX} ${baseline} L ${firstX} ${baseline} Z`;
}

function percentX(x: number): string {
  return `${(x / VIEW_WIDTH) * 100}%`;
}

function percentY(y: number): string {
  return `${(y / VIEW_HEIGHT) * 100}%`;
}

interface TrafficChartProps {
  history: TrafficSample[];
  downloadRate: number;
  uploadRate: number;
  trafficAvailable: boolean;
  connected: boolean;
  loading: boolean;
}

export function TrafficChart({
  history,
  downloadRate,
  uploadRate,
  trafficAvailable,
  connected,
  loading,
}: TrafficChartProps): ReactElement {
  const t = useTranslation();
  const { styles, cx } = useStyles();
  const { token } = theme.useToken();
  const gradientId = useId().replace(/:/g, '');
  const downGradientId = `traffic-down-${gradientId}`;
  const upGradientId = `traffic-up-${gradientId}`;
  const [hoverIndex, setHoverIndex] = useState<number | null>(null);

  const downColor = token.colorPrimary;
  const upColor = token.colorPrimaryBorder;

  const count = history.length;
  const maxValue = useMemo(() => historyMax(history), [history]);
  const scaleMax = maxValue > 0 ? maxValue * 1.15 : 1;
  const baselineY = VIEW_HEIGHT - PAD_BOTTOM;
  const plotWidth = VIEW_WIDTH - PAD_X * 2;
  const plotHeight = baselineY - PAD_TOP;

  const pointsDown: [number, number][] = [];
  const pointsUp: [number, number][] = [];
  for (let index = 0; index < count; index += 1) {
    const ratio = count > 1 ? index / (count - 1) : 1;
    const x = PAD_X + ratio * plotWidth;
    const sample = history[index];
    const downRatio = Math.min(sample.down / scaleMax, 1);
    const upRatio = Math.min(sample.up / scaleMax, 1);
    pointsDown.push([x, baselineY - downRatio * plotHeight]);
    pointsUp.push([x, baselineY - upRatio * plotHeight]);
  }

  const lineDown = buildLinePath(pointsDown);
  const lineUp = buildLinePath(pointsUp);
  const areaDown = buildAreaPath(pointsDown, lineDown, baselineY);
  const areaUp = buildAreaPath(pointsUp, lineUp, baselineY);

  let emptyMessage: string | null = null;
  if (loading) {
    emptyMessage = t('pages.traffic.chart.empty.loading');
  } else if (!connected) {
    emptyMessage = t('pages.traffic.chart.empty.offline');
  } else if (!trafficAvailable) {
    emptyMessage = t('pages.traffic.chart.empty.unavailable');
  } else if (maxValue <= 0) {
    emptyMessage = t('pages.traffic.chart.empty.idle');
  }

  const hoverEnabled = emptyMessage === null && count > 0;
  const activeIndex = hoverEnabled ? hoverIndex : null;
  const activeDown = activeIndex !== null ? pointsDown[activeIndex] : undefined;
  const activeUp = activeIndex !== null ? pointsUp[activeIndex] : undefined;
  const activeSample = activeIndex !== null ? history[activeIndex] : undefined;

  const lastDown = count > 0 && maxValue > 0 ? pointsDown[count - 1] : undefined;
  const lastUp = count > 0 && maxValue > 0 ? pointsUp[count - 1] : undefined;

  const handlePointerMove = (event: PointerEvent<HTMLDivElement>) => {
    if (!hoverEnabled) {
      return;
    }
    const rect = event.currentTarget.getBoundingClientRect();
    if (rect.width <= 0) {
      return;
    }
    const ratio = (event.clientX - rect.left) / rect.width;
    const svgX = ratio * VIEW_WIDTH;
    const clamped = Math.min(Math.max(svgX, PAD_X), VIEW_WIDTH - PAD_X);
    const index =
      count > 1 ? Math.round(((clamped - PAD_X) / plotWidth) * (count - 1)) : 0;
    const next = Math.min(Math.max(index, 0), count - 1);
    setHoverIndex((current) => (current === next ? current : next));
  };

  const handlePointerLeave = () => {
    setHoverIndex(null);
  };

  let tooltipStyle: CSSProperties | null = null;
  if (activeDown && activeSample && activeIndex !== null) {
    const xPercent = (activeDown[0] / VIEW_WIDTH) * 100;
    if (xPercent < 20) {
      tooltipStyle = { left: '2%' };
    } else if (xPercent > 80) {
      tooltipStyle = { right: '2%' };
    } else {
      tooltipStyle = { left: `${xPercent}%`, transform: 'translateX(-50%)' };
    }
  }

  return (
    <SurfaceCard className={styles.hoverCard}>
      <div className={styles.cardHeader}>
        <div className={styles.cardTitleGroup}>
          <span className={styles.cardTitle}>
            <LineChartOutlined className={styles.titleIcon} />
            {t('pages.traffic.chart.title')}
          </span>
          <span className={styles.cardHint}>
            {t('pages.traffic.chart.window', { seconds: count })}
          </span>
        </div>
        <div className={styles.chartLegend}>
          <span className={styles.legendItem}>
            <span className={styles.legendDot} style={{ backgroundColor: downColor }} />
            <span className={styles.legendLabel}>{t('pages.traffic.chart.download')}</span>
            <span className={styles.legendValue}>
              {trafficAvailable ? formatRate(downloadRate) : '—'}
            </span>
          </span>
          <span className={styles.legendItem}>
            <span className={styles.legendDot} style={{ backgroundColor: upColor }} />
            <span className={styles.legendLabel}>{t('pages.traffic.chart.upload')}</span>
            <span className={styles.legendValue}>
              {trafficAvailable ? formatRate(uploadRate) : '—'}
            </span>
          </span>
        </div>
      </div>

      <div
        className={styles.chartWrap}
        role="img"
        aria-label={t('pages.traffic.chart.aria', { seconds: count })}
        onPointerMove={handlePointerMove}
        onPointerLeave={handlePointerLeave}
      >
        <svg
          className={styles.chartSvg}
          viewBox={`0 0 ${VIEW_WIDTH} ${VIEW_HEIGHT}`}
          preserveAspectRatio="none"
          aria-hidden="true"
        >
          <defs>
            <linearGradient id={downGradientId} x1="0" y1="0" x2="0" y2="1">
              <stop offset="0%" stopColor={downColor} stopOpacity={0.3} />
              <stop offset="100%" stopColor={downColor} stopOpacity={0.02} />
            </linearGradient>
            <linearGradient id={upGradientId} x1="0" y1="0" x2="0" y2="1">
              <stop offset="0%" stopColor={upColor} stopOpacity={0.34} />
              <stop offset="100%" stopColor={upColor} stopOpacity={0.03} />
            </linearGradient>
          </defs>

          {GRID_RATIOS.map((ratio) => {
            const y = PAD_TOP + ratio * plotHeight;
            const isBaseline = ratio === 1;
            return (
              <line
                key={ratio}
                x1={PAD_X}
                x2={VIEW_WIDTH - PAD_X}
                y1={y}
                y2={y}
                stroke={isBaseline ? token.colorBorder : token.colorSplit}
                strokeOpacity={isBaseline ? 1 : 0.8}
                strokeWidth={1}
                strokeDasharray={isBaseline ? undefined : '3 5'}
                vectorEffect="non-scaling-stroke"
              />
            );
          })}

          <path d={areaDown} fill={`url(#${downGradientId})`} />
          <path d={areaUp} fill={`url(#${upGradientId})`} />
          <path
            d={lineDown}
            fill="none"
            stroke={downColor}
            strokeWidth={2.5}
            strokeLinecap="round"
            strokeLinejoin="round"
            vectorEffect="non-scaling-stroke"
          />
          <path
            d={lineUp}
            fill="none"
            stroke={upColor}
            strokeWidth={2.5}
            strokeLinecap="round"
            strokeLinejoin="round"
            vectorEffect="non-scaling-stroke"
          />
        </svg>

        <span className={styles.chartMaxLabel}>
          {t('pages.traffic.chart.maxLabel', { value: formatRate(maxValue) })}
        </span>
        <span
          className={styles.chartZeroLabel}
          style={{ top: `calc(${(baselineY / VIEW_HEIGHT) * 100}% + 4px)` }}
        >
          {t('pages.traffic.chart.zero')}
        </span>

        {activeIndex !== null && activeDown && activeUp && (
          <>
            <span
              className={styles.chartGuide}
              style={{
                left: percentX(activeDown[0]),
                top: percentY(PAD_TOP),
                bottom: `${(PAD_BOTTOM / VIEW_HEIGHT) * 100}%`,
              }}
            />
            <span
              className={styles.chartPoint}
              style={{
                left: percentX(activeDown[0]),
                top: percentY(activeDown[1]),
                borderColor: downColor,
              }}
            />
            <span
              className={styles.chartPoint}
              style={{
                left: percentX(activeUp[0]),
                top: percentY(activeUp[1]),
                borderColor: upColor,
              }}
            />
          </>
        )}

        {activeIndex === null && lastDown && lastUp && (
          <>
            <span
              className={styles.chartPoint}
              style={{
                left: percentX(lastDown[0]),
                top: percentY(lastDown[1]),
                borderColor: downColor,
              }}
            />
            <span
              className={styles.chartPoint}
              style={{
                left: percentX(lastUp[0]),
                top: percentY(lastUp[1]),
                borderColor: upColor,
              }}
            />
          </>
        )}

        {activeSample && activeIndex !== null && tooltipStyle && (
          <div className={styles.chartTooltip} style={tooltipStyle}>
            <span className={styles.tooltipTime}>
              {activeIndex === count - 1
                ? t('pages.traffic.chart.now')
                : t('pages.traffic.chart.secondsAgo', { seconds: count - 1 - activeIndex })}
            </span>
            <span className={styles.tooltipRow}>
              <span className={styles.tooltipDot} style={{ backgroundColor: downColor }} />
              <span className={styles.tooltipLabel}>{t('pages.traffic.chart.download')}</span>
              <span className={styles.tooltipValue}>{formatRate(activeSample.down)}</span>
            </span>
            <span className={styles.tooltipRow}>
              <span className={styles.tooltipDot} style={{ backgroundColor: upColor }} />
              <span className={styles.tooltipLabel}>{t('pages.traffic.chart.upload')}</span>
              <span className={styles.tooltipValue}>{formatRate(activeSample.up)}</span>
            </span>
          </div>
        )}

        {emptyMessage && (
          <div className={styles.chartOverlay}>
            <span className={cx(styles.overlayPill)}>{emptyMessage}</span>
          </div>
        )}
      </div>
    </SurfaceCard>
  );
}

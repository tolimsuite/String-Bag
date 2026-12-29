import { useId } from 'react';
import type { ReactElement } from 'react';

const VIEW_WIDTH = 300;
const VIEW_HEIGHT = 64;
const PADDING = 6;

interface SparklineProps {
  data: number[];
  color: string;
}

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

export function Sparkline({ data, color }: SparklineProps): ReactElement {
  const gradientId = `sparkline-${useId().replace(/:/g, '')}`;
  const max = Math.max(...data, 0);
  const points: [number, number][] = data.map((value, index) => {
    const ratio = data.length > 1 ? index / (data.length - 1) : 1;
    const normalized = max > 0 ? value / max : 0;
    return [
      ratio * VIEW_WIDTH,
      VIEW_HEIGHT - PADDING - normalized * (VIEW_HEIGHT - PADDING * 2),
    ];
  });
  const line = buildLinePath(points);
  const area = points.length > 0 ? `${line} L ${VIEW_WIDTH} ${VIEW_HEIGHT} L 0 ${VIEW_HEIGHT} Z` : '';

  return (
    <svg
      width="100%"
      height="100%"
      viewBox={`0 0 ${VIEW_WIDTH} ${VIEW_HEIGHT}`}
      preserveAspectRatio="none"
      aria-hidden="true"
      style={{ display: 'block' }}
    >
      <defs>
        <linearGradient id={gradientId} x1="0" y1="0" x2="0" y2="1">
          <stop offset="0%" stopColor={color} stopOpacity={0.3} />
          <stop offset="100%" stopColor={color} stopOpacity={0.02} />
        </linearGradient>
      </defs>
      <path d={area} fill={`url(#${gradientId})`} />
      <path
        d={line}
        fill="none"
        stroke={color}
        strokeWidth={2.5}
        strokeLinecap="round"
        vectorEffect="non-scaling-stroke"
      />
    </svg>
  );
}

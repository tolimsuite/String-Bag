const BYTE_UNITS = ['B', 'KB', 'MB', 'GB', 'TB'];

export function formatBytes(bytes: number): string {
  if (!Number.isFinite(bytes) || bytes <= 0) {
    return '0 B';
  }
  let value = bytes;
  let unitIndex = 0;
  while (value >= 1024 && unitIndex < BYTE_UNITS.length - 1) {
    value /= 1024;
    unitIndex += 1;
  }
  if (unitIndex === 0) {
    return `${Math.round(value)} B`;
  }
  return `${value.toFixed(value >= 100 ? 0 : 1)} ${BYTE_UNITS[unitIndex]}`;
}

export function splitRate(bytesPerSecond: number): { value: string; unit: string } {
  if (!Number.isFinite(bytesPerSecond) || bytesPerSecond <= 0) {
    return { value: '0.0', unit: 'B/s' };
  }
  let value = bytesPerSecond;
  let unitIndex = 0;
  while (value >= 1024 && unitIndex < BYTE_UNITS.length - 1) {
    value /= 1024;
    unitIndex += 1;
  }
  if (unitIndex === 0) {
    return {
      value: value >= 100 ? String(Math.round(value)) : value.toFixed(1),
      unit: 'B/s',
    };
  }
  return { value: value.toFixed(1), unit: `${BYTE_UNITS[unitIndex]}/s` };
}

export function formatRate(bytesPerSecond: number): string {
  const { value, unit } = splitRate(bytesPerSecond);
  return `${value} ${unit}`;
}

export function formatDuration(seconds: number): string {
  const total = Math.max(0, Math.floor(seconds));
  const hours = Math.floor(total / 3600);
  const minutes = Math.floor((total % 3600) / 60);
  const rest = total % 60;
  return [hours, minutes, rest].map((part) => String(part).padStart(2, '0')).join(':');
}

export function formatMegaBytes(bytes: number): string {
  if (!Number.isFinite(bytes) || bytes <= 0) {
    return '0.0';
  }
  return (bytes / (1024 * 1024)).toFixed(1);
}

export function formatPlatform(platform: string): string {
  const names: Record<string, string> = {
    macos: 'macOS',
    linux: 'Linux',
    windows: 'Windows',
  };
  return names[platform] ?? platform;
}

export function formatLatency(milliseconds: number | null): string {
  if (milliseconds === null || !Number.isFinite(milliseconds)) {
    return '--';
  }
  return milliseconds >= 100 ? `${Math.round(milliseconds)} ms` : `${milliseconds.toFixed(1)} ms`;
}

export function formatAlgorithmName(kind: string): string {
  const names: Record<string, string> = {
    reno: 'Reno',
    cubic: 'Cubic',
    bbr: 'BBR',
  };
  return names[kind] ?? `${kind.slice(0, 1).toUpperCase()}${kind.slice(1)}`;
}

export function formatClockTime(timestampMs: number, withSeconds = false): string {
  const date = new Date(timestampMs);
  const hours = String(date.getHours()).padStart(2, '0');
  const minutes = String(date.getMinutes()).padStart(2, '0');
  if (!withSeconds) {
    return `${hours}:${minutes}`;
  }
  const seconds = String(date.getSeconds()).padStart(2, '0');
  return `${hours}:${minutes}:${seconds}`;
}

import { useTranslation } from '@/locales';
import { Tag } from 'antd';
import type { ReactElement } from 'react';

import {
  EVENT_SEVERITY_COLORS,
  eventKindKey,
  severityKey,
  type EventKind,
  type EventSeverity,
} from '../shared';

export function EventKindTag({ kind }: { kind: EventKind }): ReactElement {
  const t = useTranslation();
  return <Tag>{t(eventKindKey(kind))}</Tag>;
}

export function SeverityTag({
  severity,
}: {
  severity: EventSeverity | null;
}): ReactElement | null {
  const t = useTranslation();
  if (!severity) {
    return null;
  }
  return <Tag color={EVENT_SEVERITY_COLORS[severity]}>{t(severityKey(severity))}</Tag>;
}

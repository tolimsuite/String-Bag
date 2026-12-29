import { SurfaceCard } from '@/components';
import { useTranslation } from '@/locales';
import { isTauriRuntime } from '@/requests';
import { getErrorMessage } from '@/utils';
import { PlayCircleOutlined } from '@ant-design/icons';
import { Button } from 'antd';
import { useEffect, useRef, useState } from 'react';
import type { ReactElement } from 'react';

import {
  buildInitialValues,
  ToolInputError,
  type ToolDefinition,
  type ToolField,
  type ToolFieldValue,
  type ToolValues,
} from '../model';
import useStyles from '../style';
import { ToolFieldControl } from './tool-field';
import { ToolIcon } from './tool-icon';
import { ToolResult, type ToolRunStatus } from './tool-result';

interface ToolCardProps {
  tool: ToolDefinition;
}

export function ToolCard({ tool }: ToolCardProps): ReactElement {
  const t = useTranslation();
  const { styles, cx } = useStyles();
  const [values, setValues] = useState<ToolValues>(() => buildInitialValues(tool.fields));
  const [status, setStatus] = useState<ToolRunStatus>('idle');
  const [result, setResult] = useState<unknown>(undefined);
  const [error, setError] = useState<string | null>(null);
  const runIdRef = useRef(0);

  useEffect(
    () => () => {
      runIdRef.current += 1;
    },
    [],
  );

  const fields = tool.fields ?? [];

  const handleFieldChange = (name: string, value: ToolFieldValue) => {
    setValues((current) => ({ ...current, [name]: value }));
  };

  const fail = (message: string) => {
    setResult(undefined);
    setError(message);
    setStatus('error');
  };

  const handleRun = async () => {
    if (status === 'loading') {
      return;
    }
    if (!isTauriRuntime()) {
      fail(t('pages.tools.offline'));
      return;
    }
    for (const field of fields) {
      if (!field.required) {
        continue;
      }
      const value = values[field.name];
      const empty =
        value === null || value === undefined || (typeof value === 'string' && value.trim() === '');
      if (empty) {
        fail(t('pages.tools.error.fieldRequired', { field: t(field.labelKey) }));
        return;
      }
    }
    const runId = runIdRef.current + 1;
    runIdRef.current = runId;
    setStatus('loading');
    setError(null);
    try {
      const data = await tool.run(values);
      if (runIdRef.current !== runId) {
        return;
      }
      setResult(data);
      setStatus('success');
    } catch (caught) {
      if (runIdRef.current !== runId) {
        return;
      }
      fail(
        caught instanceof ToolInputError
          ? t(caught.key, caught.params)
          : getErrorMessage(caught),
      );
    }
  };

  const resolveField = (field: ToolField): ToolField =>
    fields.length === 1 && field.kind !== 'switch' && !field.wide ? { ...field, wide: true } : field;

  return (
    <SurfaceCard className={cx(styles.card, tool.wide && styles.cardWide)}>
      <div className={styles.cardHeader}>
        <span className={styles.cardIcon}>
          <ToolIcon name={tool.icon} />
        </span>
        <div className={styles.cardHeading}>
          <div className={styles.cardTitleRow}>
            <span className={styles.cardTitle}>{t(tool.titleKey)}</span>
            <span className={styles.commandChips}>
              {tool.commands.map((command) => (
                <span key={command} className={styles.commandChip}>
                  {command}
                </span>
              ))}
            </span>
          </div>
          <p className={styles.cardDesc}>{t(tool.descriptionKey)}</p>
        </div>
      </div>

      {fields.length > 0 && (
        <div className={cx(styles.form, tool.wide && styles.formWide)}>
          {fields.map((field) => {
            const resolved = resolveField(field);
            return (
              <ToolFieldControl
                key={field.name}
                field={resolved}
                value={values[field.name] ?? null}
                onChange={(value) => handleFieldChange(field.name, value)}
              />
            );
          })}
        </div>
      )}

      <div className={styles.actions}>
        <Button
          type="primary"
          icon={<PlayCircleOutlined />}
          loading={status === 'loading'}
          onClick={() => void handleRun()}
        >
          {status === 'loading' ? t('pages.tools.running') : t('pages.tools.run')}
        </Button>
      </div>

      <ToolResult status={status} result={result} error={error} view={tool.resultView} />
    </SurfaceCard>
  );
}

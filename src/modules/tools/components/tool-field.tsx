import { useTranslation } from '@/locales';
import { Input, InputNumber, Select, Switch } from 'antd';
import type { ReactElement } from 'react';

import type { ToolField, ToolFieldValue } from '../model';
import useStyles from '../style';

interface ToolFieldControlProps {
  field: ToolField;
  value: ToolFieldValue;
  onChange: (value: ToolFieldValue) => void;
}

export function ToolFieldControl({
  field,
  value,
  onChange,
}: ToolFieldControlProps): ReactElement {
  const t = useTranslation();
  const { styles, cx } = useStyles();
  const placeholder = field.placeholderKey ? t(field.placeholderKey) : undefined;
  const label = t(field.labelKey);

  if (field.kind === 'switch') {
    const toggle = (
      <Switch
        checked={value === true}
        aria-label={label}
        onChange={(checked) => onChange(checked)}
      />
    );
    if (field.wide) {
      return (
        <div className={cx(styles.field, styles.fieldWide)}>
          <div className={styles.switchRow}>
            <span className={styles.fieldLabel}>{t(field.labelKey)}</span>
            {toggle}
          </div>
          {field.hintKey && <span className={styles.fieldHint}>{t(field.hintKey)}</span>}
        </div>
      );
    }
    return (
      <div className={styles.field}>
        <span className={styles.fieldLabel}>{t(field.labelKey)}</span>
        <div className={cx(styles.switchRow, styles.switchRowStart)}>{toggle}</div>
        {field.hintKey && <span className={styles.fieldHint}>{t(field.hintKey)}</span>}
      </div>
    );
  }

  let control: ReactElement;
  if (field.kind === 'number') {
    control = (
      <InputNumber
        className={styles.control}
        aria-label={label}
        value={typeof value === 'number' ? value : null}
        min={field.min}
        max={field.max}
        step={field.step}
        placeholder={placeholder}
        onChange={(next: number | null) => onChange(typeof next === 'number' ? next : null)}
      />
    );
  } else if (field.kind === 'textarea') {
    control = (
      <Input.TextArea
        className={cx(styles.control, field.mono && styles.monoInput)}
        aria-label={label}
        value={typeof value === 'string' ? value : ''}
        placeholder={placeholder}
        autoSize={{ minRows: field.rows ?? 3, maxRows: (field.rows ?? 3) + 4 }}
        onChange={(event) => onChange(event.target.value)}
      />
    );
  } else if (field.kind === 'select') {
    control = (
      <Select
        className={styles.control}
        aria-label={label}
        value={typeof value === 'string' ? value : undefined}
        options={(field.options ?? []).map((option) => ({
          value: option.value,
          label: t(option.labelKey),
        }))}
        onChange={(next: string) => onChange(next)}
      />
    );
  } else {
    control = (
      <Input
        className={cx(styles.control, field.mono && styles.monoInput)}
        aria-label={label}
        value={typeof value === 'string' ? value : ''}
        placeholder={placeholder}
        onChange={(event) => onChange(event.target.value)}
      />
    );
  }

  return (
    <div className={cx(styles.field, field.wide && styles.fieldWide)}>
      <span className={styles.fieldLabel}>{t(field.labelKey)}</span>
      {control}
      {field.hintKey && <span className={styles.fieldHint}>{t(field.hintKey)}</span>}
    </div>
  );
}

import { createStyles } from 'antd-style';
import type { ReactElement, ReactNode } from 'react';

const useStyles = createStyles(({ css, token }) => ({
  panel: css({
    display: 'flex',
    flexDirection: 'column',
    padding: '4px 18px',
    borderRadius: 16,
    backgroundColor: token.colorFillQuaternary,
  }),
  row: css({
    display: 'flex',
    alignItems: 'flex-start',
    justifyContent: 'space-between',
    gap: 24,
    padding: '13px 0',
    borderBottom: `1px solid ${token.colorSplit}`,
    '&:last-child': {
      borderBottom: 'none',
    },
  }),
  label: css({
    flex: 'none',
    color: token.colorText,
    fontSize: 14,
  }),
  value: css({
    minWidth: 0,
    color: token.colorTextSecondary,
    fontSize: 14,
    textAlign: 'right',
    fontVariantNumeric: 'tabular-nums',
    wordBreak: 'break-word',
  }),
  valueDanger: css({
    color: token.colorError,
  }),
  valueSuccess: css({
    color: token.colorSuccess,
  }),
  valueWrap: css({
    wordBreak: 'break-all',
  }),
}));

export interface KeyValueItem {
  label: ReactNode;
  value: ReactNode;
  tone?: 'default' | 'danger' | 'success';
  wrap?: boolean;
}

interface KeyValuePanelProps {
  items: KeyValueItem[];
  className?: string;
}

export function KeyValuePanel({ items, className }: KeyValuePanelProps): ReactElement {
  const { styles, cx } = useStyles();
  return (
    <div className={cx(styles.panel, className)}>
      {items.map((item, index) => (
        <div key={index} className={styles.row}>
          <span className={styles.label}>{item.label}</span>
          <span
            className={cx(
              styles.value,
              item.tone === 'danger' && styles.valueDanger,
              item.tone === 'success' && styles.valueSuccess,
              item.wrap && styles.valueWrap,
            )}
          >
            {item.value}
          </span>
        </div>
      ))}
    </div>
  );
}

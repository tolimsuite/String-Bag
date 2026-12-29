import { createStyles } from 'antd-style';
import type { ReactElement, ReactNode } from 'react';

const useStyles = createStyles(({ css, token }) => ({
  tile: css({
    display: 'flex',
    flexDirection: 'column',
    gap: 4,
    minWidth: 0,
    padding: '12px 14px',
    borderRadius: 14,
    backgroundColor: token.colorFillQuaternary,
  }),
  label: css({
    display: 'inline-flex',
    alignItems: 'center',
    gap: 6,
    overflow: 'hidden',
    color: token.colorTextSecondary,
    fontSize: 12,
    fontWeight: 600,
    textOverflow: 'ellipsis',
    whiteSpace: 'nowrap',
  }),
  value: css({
    color: token.colorText,
    fontSize: 26,
    fontWeight: 700,
    lineHeight: 1.15,
    letterSpacing: '-0.02em',
    fontVariantNumeric: 'tabular-nums',
    whiteSpace: 'nowrap',
    overflow: 'hidden',
    textOverflow: 'ellipsis',
  }),
  valueDanger: css({
    color: token.colorError,
  }),
  valueSuccess: css({
    color: token.colorSuccess,
  }),
  valuePrimary: css({
    color: token.colorPrimary,
  }),
  sub: css({
    overflow: 'hidden',
    color: token.colorTextSecondary,
    fontSize: 11,
    textOverflow: 'ellipsis',
    whiteSpace: 'nowrap',
  }),
}));

export type StatTone = 'default' | 'danger' | 'success' | 'primary';

interface StatTileProps {
  label: ReactNode;
  value: ReactNode;
  sub?: ReactNode;
  tone?: StatTone;
  className?: string;
}

export function StatTile({ label, value, sub, tone = 'default', className }: StatTileProps): ReactElement {
  const { styles, cx } = useStyles();
  return (
    <div className={cx(styles.tile, className)}>
      <span className={styles.label}>{label}</span>
      <span
        className={cx(
          styles.value,
          tone === 'danger' && styles.valueDanger,
          tone === 'success' && styles.valueSuccess,
          tone === 'primary' && styles.valuePrimary,
        )}
      >
        {value}
      </span>
      {sub !== undefined && sub !== null && <span className={styles.sub}>{sub}</span>}
    </div>
  );
}

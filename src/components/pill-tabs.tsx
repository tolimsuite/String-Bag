import { createStyles } from 'antd-style';
import type { ReactElement, ReactNode } from 'react';

const useStyles = createStyles(({ css, token }) => ({
  root: css({
    display: 'inline-flex',
    alignItems: 'center',
    gap: 4,
    padding: 4,
    borderRadius: 999,
    backgroundColor: token.colorFillQuaternary,
  }),
  rootStretch: css({
    display: 'flex',
    width: '100%',
  }),
  button: css({
    display: 'inline-flex',
    alignItems: 'center',
    justifyContent: 'center',
    gap: 6,
    flex: '0 1 auto',
    padding: '7px 16px',
    border: 0,
    borderRadius: 999,
    backgroundColor: 'transparent',
    color: token.colorTextSecondary,
    fontSize: 13,
    fontWeight: 600,
    lineHeight: 1.5,
    whiteSpace: 'nowrap',
    cursor: 'pointer',
    transition: 'background-color 0.2s, color 0.2s',
    '&:hover': {
      color: token.colorText,
    },
    '&:focus-visible': {
      outline: `2px solid ${token.colorPrimary}`,
      outlineOffset: 2,
    },
  }),
  buttonStretch: css({
    flex: 1,
  }),
  buttonSmall: css({
    padding: '4px 12px',
    fontSize: 12,
  }),
  buttonActive: css({
    backgroundColor: token.colorPrimary,
    color: token.colorTextLightSolid,
    '&:hover': {
      color: token.colorTextLightSolid,
      backgroundColor: token.colorPrimaryHover,
    },
  }),
}));

export interface PillTabOption<T extends string> {
  key: T;
  label: string;
  icon?: ReactNode;
}

interface PillTabsProps<T extends string> {
  options: PillTabOption<T>[];
  value: T;
  onChange: (value: T) => void;
  ariaLabel?: string;
  size?: 'default' | 'small';
  stretch?: boolean;
  className?: string;
}

export function PillTabs<T extends string>({
  options,
  value,
  onChange,
  ariaLabel,
  size = 'default',
  stretch = false,
  className,
}: PillTabsProps<T>): ReactElement {
  const { styles, cx } = useStyles();
  return (
    <div
      role="tablist"
      aria-label={ariaLabel}
      className={cx(styles.root, stretch && styles.rootStretch, className)}
    >
      {options.map((option) => (
        <button
          key={option.key}
          type="button"
          role="tab"
          aria-selected={value === option.key}
          className={cx(
            styles.button,
            size === 'small' && styles.buttonSmall,
            stretch && styles.buttonStretch,
            value === option.key && styles.buttonActive,
          )}
          onClick={() => onChange(option.key)}
        >
          {option.icon}
          {option.label}
        </button>
      ))}
    </div>
  );
}

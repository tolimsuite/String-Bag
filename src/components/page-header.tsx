import { createStyles } from 'antd-style';
import type { ReactElement, ReactNode } from 'react';

const useStyles = createStyles(({ css, token }) => ({
  header: css({
    display: 'flex',
    alignItems: 'center',
    justifyContent: 'space-between',
    gap: token.margin,
    minHeight: 42,
  }),
  left: css({
    display: 'flex',
    alignItems: 'center',
    gap: token.margin,
    flex: 1,
    minWidth: 0,
  }),
  title: css({
    margin: 0,
    color: token.colorText,
    fontSize: 24,
    fontWeight: 700,
    letterSpacing: '-0.02em',
    lineHeight: 1.3,
    whiteSpace: 'nowrap',
  }),
  actions: css({
    display: 'inline-flex',
    alignItems: 'center',
    gap: 10,
    flex: 'none',
  }),
}));

interface PageHeaderProps {
  title: ReactNode;
  children?: ReactNode;
  actions?: ReactNode;
  className?: string;
}

export function PageHeader({ title, children, actions, className }: PageHeaderProps): ReactElement {
  const { styles, cx } = useStyles();
  return (
    <div className={cx(styles.header, className)}>
      <div className={styles.left}>
        <h1 className={styles.title}>{title}</h1>
        {children}
      </div>
      {actions && <div className={styles.actions}>{actions}</div>}
    </div>
  );
}

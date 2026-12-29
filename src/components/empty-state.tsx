import { createStyles } from 'antd-style';
import { Empty } from 'antd';
import type { ReactElement, ReactNode } from 'react';

const useStyles = createStyles(({ css, token }) => ({
  root: css({
    display: 'flex',
    flexDirection: 'column',
    alignItems: 'center',
    justifyContent: 'center',
    gap: 8,
    padding: '32px 16px',
    color: token.colorTextSecondary,
  }),
}));

interface EmptyStateProps {
  description?: ReactNode;
  children?: ReactNode;
  image?: 'simple' | 'default';
  className?: string;
}

export function EmptyState({
  description,
  children,
  image = 'simple',
  className,
}: EmptyStateProps): ReactElement {
  const { styles, cx } = useStyles();
  return (
    <div className={cx(styles.root, className)}>
      <Empty
        image={image === 'simple' ? Empty.PRESENTED_IMAGE_SIMPLE : Empty.PRESENTED_IMAGE_DEFAULT}
        description={description}
      />
      {children}
    </div>
  );
}

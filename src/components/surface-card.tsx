import { createStyles } from 'antd-style';
import type { HTMLAttributes, ReactElement } from 'react';

const useStyles = createStyles(({ css, token }) => ({
  card: css({
    position: 'relative',
    display: 'flex',
    flexDirection: 'column',
    minWidth: 0,
    padding: 20,
    borderRadius: 20,
    backgroundColor: token.colorBgContainer,
    boxShadow: token.boxShadowTertiary,
  }),
}));

export type SurfaceCardProps = HTMLAttributes<HTMLDivElement>;

export function SurfaceCard({ className, children, ...rest }: SurfaceCardProps): ReactElement {
  const { styles, cx } = useStyles();
  return (
    <div className={cx(styles.card, className)} {...rest}>
      {children}
    </div>
  );
}

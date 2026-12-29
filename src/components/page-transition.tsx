import { createStyles } from 'antd-style';
import gsap from 'gsap';
import { useLayoutEffect, useRef } from 'react';
import type { ReactElement, ReactNode } from 'react';

const useStyles = createStyles(({ css }) => ({
  wrap: css({
    display: 'flex',
    flexDirection: 'column',
    minWidth: 0,
    flex: 1,
  }),
}));

interface PageTransitionProps {
  transitionKey: string;
  children: ReactNode;
}

export function PageTransition({ transitionKey, children }: PageTransitionProps): ReactElement {
  const { styles } = useStyles();
  const ref = useRef<HTMLDivElement>(null);

  useLayoutEffect(() => {
    const element = ref.current;
    if (!element) {
      return undefined;
    }
    const reduced =
      typeof window.matchMedia === 'function' &&
      window.matchMedia('(prefers-reduced-motion: reduce)').matches;
    if (reduced) {
      return undefined;
    }
    const context = gsap.context(() => {
      gsap.fromTo(
        element,
        { opacity: 0, y: 8 },
        { opacity: 1, y: 0, duration: 0.3, ease: 'power2.out', clearProps: 'transform,opacity' },
      );
    }, element);
    return () => context.revert();
  }, [transitionKey]);

  return (
    <div ref={ref} className={styles.wrap}>
      {children}
    </div>
  );
}

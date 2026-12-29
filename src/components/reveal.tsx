import gsap from 'gsap';
import { useLayoutEffect, useRef } from 'react';
import type { ReactElement, ReactNode } from 'react';

interface RevealProps {
  children: ReactNode;
  className?: string;
  delay?: number;
  y?: number;
  duration?: number;
}

export function Reveal({
  children,
  className,
  delay = 0,
  y = 12,
  duration = 0.45,
}: RevealProps): ReactElement {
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
        { opacity: 0, y },
        { opacity: 1, y: 0, duration, delay, ease: 'power2.out', clearProps: 'transform,opacity' },
      );
    }, element);
    return () => context.revert();
  }, [delay, duration, y]);

  return (
    <div ref={ref} className={className}>
      {children}
    </div>
  );
}

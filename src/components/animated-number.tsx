import gsap from 'gsap';
import { useLayoutEffect, useRef } from 'react';
import type { ReactElement } from 'react';

function formatNumber(value: number, decimals: number, separator: boolean): string {
  const fixed = value.toFixed(Math.max(0, decimals));
  if (!separator) {
    return fixed;
  }
  const [integerPart, fractionPart] = fixed.split('.');
  const grouped = integerPart.replace(/\B(?=(\d{3})+(?!\d))/g, ',');
  return fractionPart === undefined ? grouped : `${grouped}.${fractionPart}`;
}

function prefersReducedMotion(): boolean {
  return (
    typeof window !== 'undefined' &&
    typeof window.matchMedia === 'function' &&
    window.matchMedia('(prefers-reduced-motion: reduce)').matches
  );
}

interface AnimatedNumberProps {
  value: number;
  decimals?: number;
  duration?: number;
  prefix?: string;
  suffix?: string;
  separator?: boolean;
  className?: string;
}

export function AnimatedNumber({
  value,
  decimals = 0,
  duration = 0.7,
  prefix = '',
  suffix = '',
  separator = true,
  className,
}: AnimatedNumberProps): ReactElement {
  const ref = useRef<HTMLSpanElement>(null);
  const previousRef = useRef(0);
  const mountedRef = useRef(false);

  useLayoutEffect(() => {
    const element = ref.current;
    if (!element) {
      return undefined;
    }
    const render = (current: number) => {
      element.textContent = `${prefix}${formatNumber(current, decimals, separator)}${suffix}`;
    };
    const from = mountedRef.current ? previousRef.current : 0;
    mountedRef.current = true;
    if (prefersReducedMotion() || from === value) {
      render(value);
      previousRef.current = value;
      return undefined;
    }
    const state = { current: from };
    const tween = gsap.to(state, {
      current: value,
      duration,
      ease: 'power2.out',
      onUpdate: () => render(state.current),
      onComplete: () => {
        previousRef.current = value;
      },
    });
    return () => {
      previousRef.current = state.current;
      tween.kill();
    };
  }, [decimals, duration, prefix, separator, suffix, value]);

  return (
    <span ref={ref} className={className}>
      {prefix}
      {formatNumber(value, decimals, separator)}
      {suffix}
    </span>
  );
}

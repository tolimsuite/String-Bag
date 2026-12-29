import { useTranslation } from '@/locales';
import { copyText } from '@/utils';
import { CheckOutlined, CloseOutlined, CopyOutlined } from '@ant-design/icons';
import { Button } from 'antd';
import type { ButtonProps } from 'antd';
import { useCallback, useEffect, useRef, useState } from 'react';
import type { ReactElement } from 'react';

export type CopyState = 'idle' | 'copied' | 'failed';

export function useCopyFeedback(): { state: CopyState; copy: (text: string) => void } {
  const [state, setState] = useState<CopyState>('idle');
  const timerRef = useRef<number | null>(null);
  const mountedRef = useRef(true);

  useEffect(() => {
    mountedRef.current = true;
    return () => {
      mountedRef.current = false;
      if (timerRef.current !== null) {
        window.clearTimeout(timerRef.current);
      }
    };
  }, []);

  const copy = useCallback((text: string) => {
    const show = (next: CopyState) => {
      if (!mountedRef.current) {
        return;
      }
      setState(next);
      if (timerRef.current !== null) {
        window.clearTimeout(timerRef.current);
      }
      timerRef.current = window.setTimeout(() => {
        if (mountedRef.current) {
          setState('idle');
        }
      }, 1600);
    };
    void copyText(text).then(
      () => show('copied'),
      () => show('failed'),
    );
  }, []);

  return { state, copy };
}

interface CopyButtonProps {
  text: string;
  label: string;
  type?: ButtonProps['type'];
  size?: ButtonProps['size'];
  className?: string;
}

export function CopyButton({
  text,
  label,
  type = 'text',
  size = 'small',
  className,
}: CopyButtonProps): ReactElement {
  const t = useTranslation();
  const { state, copy } = useCopyFeedback();
  const display =
    state === 'copied'
      ? t('pages.tools.copied')
      : state === 'failed'
        ? t('pages.tools.copyFailed')
        : label;
  const icon =
    state === 'copied' ? <CheckOutlined /> : state === 'failed' ? <CloseOutlined /> : <CopyOutlined />;

  return (
    <Button
      className={className}
      type={type}
      size={size}
      icon={icon}
      aria-label={label}
      onClick={(event) => {
        event.stopPropagation();
        copy(text);
      }}
    >
      {display}
    </Button>
  );
}

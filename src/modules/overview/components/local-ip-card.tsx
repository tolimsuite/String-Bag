import { useTranslation } from '@/locales';
import { copyText } from '@/utils';
import { CheckOutlined, CopyOutlined, LaptopOutlined } from '@ant-design/icons';
import { App, Button, Tooltip } from 'antd';
import { useEffect, useRef, useState } from 'react';
import type { ReactElement } from 'react';

import useStyles from '../style';

interface LocalIpCardProps {
  ip: string | null;
}

export function LocalIpCard({ ip }: LocalIpCardProps): ReactElement {
  const t = useTranslation();
  const { styles } = useStyles();
  const { message } = App.useApp();
  const [copied, setCopied] = useState(false);
  const timerRef = useRef<number | undefined>(undefined);
  const copyLabel = t('pages.overview.localIp.copy');

  useEffect(
    () => () => {
      if (timerRef.current !== undefined) {
        window.clearTimeout(timerRef.current);
      }
    },
    [],
  );

  const handleCopy = async () => {
    if (!ip) {
      return;
    }
    try {
      await copyText(ip);
      setCopied(true);
      message.success(t('pages.overview.localIp.copied'));
      if (timerRef.current !== undefined) {
        window.clearTimeout(timerRef.current);
      }
      timerRef.current = window.setTimeout(() => setCopied(false), 1600);
    } catch {
      message.error(t('pages.overview.localIp.copyFailed'));
    }
  };

  return (
    <section className={styles.card}>
      <div className={styles.cardTitleRowBetween}>
        <span className={styles.cardTitle}>
          <LaptopOutlined className={styles.titleIcon} />
          {t('pages.overview.localIp.title')}
        </span>
        <Tooltip title={copyLabel}>
          <Button
            type="text"
            shape="circle"
            size="small"
            aria-label={copyLabel}
            disabled={!ip}
            icon={copied ? <CheckOutlined /> : <CopyOutlined />}
            onClick={() => void handleCopy()}
          />
        </Tooltip>
      </div>
      <div className={styles.localIpValue}>{ip ?? '--'}</div>
    </section>
  );
}

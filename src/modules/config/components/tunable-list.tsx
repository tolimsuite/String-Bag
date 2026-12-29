import {
  ContextMenu,
  EmptyState,
  PillTabs,
  SurfaceCard,
  type PillTabOption,
} from '@/components';
import { useTranslation, type MessageKey } from '@/locales';
import { copyText } from '@/utils';
import {
  CopyOutlined,
  QuestionCircleOutlined,
  ReloadOutlined,
  SafetyCertificateOutlined,
  SearchOutlined,
  SlidersOutlined,
} from '@ant-design/icons';
import { Alert, App, Button, Input, Spin } from 'antd';
import type { MenuProps } from 'antd';
import { useMemo, useState } from 'react';
import type { ReactElement } from 'react';

import type { TuningConfigController } from '../hooks/use-tuning-config';
import { tunableKindLabel, type Tunable, type TunableFilter } from '../model';
import useStyles from '../style';

const FILTER_LABEL_KEYS: Record<TunableFilter, MessageKey> = {
  all: 'pages.config.tunables.filter.all',
  supported: 'pages.config.tunables.filter.supported',
  root: 'pages.config.tunables.filter.root',
  unsupported: 'pages.config.tunables.filter.unsupported',
};

const FILTER_PREDICATES: Record<TunableFilter, (item: Tunable) => boolean> = {
  all: () => true,
  supported: (item) => item.supported,
  root: (item) => item.requires_root,
  unsupported: (item) => !item.supported,
};

interface TunableListProps {
  state: TuningConfigController;
}

export function TunableList({ state }: TunableListProps): ReactElement {
  const t = useTranslation();
  const { styles, cx } = useStyles();
  const { message } = App.useApp();
  const { items: tunables, loading, error, reload, clearError } = state.tunables;
  const { available } = state;

  const [query, setQuery] = useState('');
  const [filter, setFilter] = useState<TunableFilter>('all');

  const counts = useMemo(
    () => ({
      all: tunables.length,
      supported: tunables.filter((item) => item.supported).length,
      root: tunables.filter((item) => item.requires_root).length,
      unsupported: tunables.filter((item) => !item.supported).length,
    }),
    [tunables],
  );

  const filtered = useMemo(() => {
    const normalized = query.trim().toLowerCase();
    return tunables.filter((item) => {
      if (!FILTER_PREDICATES[filter](item)) {
        return false;
      }
      if (!normalized) {
        return true;
      }
      return `${item.key} ${item.description}`.toLowerCase().includes(normalized);
    });
  }, [filter, query, tunables]);

  const filterOptions: PillTabOption<TunableFilter>[] = (
    ['all', 'supported', 'root', 'unsupported'] as TunableFilter[]
  ).map((key) => ({
    key,
    label: `${t(FILTER_LABEL_KEYS[key])} ${counts[key]}`,
  }));

  const handleCopy = async (text: string) => {
    try {
      await copyText(text);
      message.success(t('pages.config.copied'));
    } catch {
      message.error(t('pages.config.copyFailed'));
    }
  };

  const buildMenuItems = (item: Tunable): MenuProps['items'] => [
    {
      key: 'copyKey',
      icon: <CopyOutlined />,
      label: t('pages.config.tunables.context.copyKey'),
    },
    {
      key: 'copyValue',
      icon: <CopyOutlined />,
      label: t('pages.config.tunables.context.copyValue'),
      disabled: item.value === null,
    },
  ];

  const handleMenuClick = (item: Tunable, key: string) => {
    if (key === 'copyKey') {
      void handleCopy(item.key);
    } else if (key === 'copyValue' && item.value !== null) {
      void handleCopy(item.value);
    }
  };

  const hasActiveFilter = query.trim().length > 0 || filter !== 'all';

  return (
    <div className={styles.section}>
      <SurfaceCard className={styles.sectionCard}>
        <div className={styles.sectionHeader}>
          <div className={styles.sectionHeading}>
            <h2 className={styles.sectionTitle}>
              <SlidersOutlined className={styles.sectionTitleIcon} />
              {t('pages.config.tunables.title')}
            </h2>
            <p className={styles.sectionSubtitle}>{t('pages.config.tunables.subtitle')}</p>
          </div>
          <div className={styles.sectionActions}>
            <Button
              icon={<ReloadOutlined />}
              loading={loading}
              disabled={!available}
              className={styles.secondaryButton}
              onClick={() => void reload()}
            >
              {t('pages.config.tunables.refresh')}
            </Button>
          </div>
        </div>

        <div className={styles.tunableToolbar}>
          <Input
            allowClear
            prefix={<SearchOutlined />}
            placeholder={t('pages.config.tunables.searchPlaceholder')}
            aria-label={t('pages.config.tunables.searchPlaceholder')}
            value={query}
            disabled={!available}
            onChange={(event) => setQuery(event.target.value)}
            className={styles.searchInput}
          />
          <PillTabs
            options={filterOptions}
            value={filter}
            onChange={setFilter}
            size="small"
            ariaLabel={t('pages.config.tunables.title')}
          />
        </div>

        {available && (
          <div className={styles.tunableSummaryRow}>
            <span className={styles.summaryText}>
              {hasActiveFilter
                ? t('pages.config.tunables.filteredSummary', {
                    shown: filtered.length,
                    total: tunables.length,
                  })
                : t('pages.config.tunables.countSummary', {
                    total: counts.all,
                    supported: counts.supported,
                  })}
            </span>
            {tunables.length > 0 && (
              <span className={styles.hintText}>
                <QuestionCircleOutlined />
                {t('pages.config.tunables.hint')}
              </span>
            )}
          </div>
        )}

        {error && (
          <Alert
            type="error"
            showIcon
            closable={{ onClose: clearError, 'aria-label': t('pages.config.close') }}
            title={t('pages.config.tunables.loadFailed')}
            description={error}
            action={
              <Button size="small" loading={loading} onClick={() => void reload()}>
                {t('pages.config.retry')}
              </Button>
            }
          />
        )}

        {!available ? (
          <EmptyState description={t('pages.config.offline.empty')} />
        ) : loading && tunables.length === 0 ? (
          <div className={styles.loadingBox}>
            <Spin />
            <span>{t('pages.config.tunables.loading')}</span>
          </div>
        ) : tunables.length === 0 ? (
          error ? null : <EmptyState description={t('pages.config.tunables.empty')} />
        ) : filtered.length === 0 ? (
          <EmptyState description={t('pages.config.tunables.noResults')} />
        ) : (
          <div className={styles.tunableList}>
            {filtered.map((item) => {
              const value = item.value;
              const hasValue = value !== null && value !== '';
              return (
                <ContextMenu
                  key={item.key}
                  items={buildMenuItems(item)}
                  onClick={({ key }) => handleMenuClick(item, key)}
                >
                  <div className={styles.tunableRow}>
                    <div className={styles.tunableMain}>
                      <div className={styles.tunableKeyLine}>
                        <span className={styles.tunableKey}>{item.key}</span>
                        <span className={cx(styles.tag, styles.tagKind)}>
                          {tunableKindLabel(item.kind, t)}
                        </span>
                        {item.supported ? (
                          <span className={cx(styles.tag, styles.tagSupported)}>
                            {t('pages.config.tunables.tag.supported')}
                          </span>
                        ) : (
                          <span className={cx(styles.tag, styles.tagUnsupported)}>
                            {t('pages.config.tunables.tag.unsupported')}
                          </span>
                        )}
                        {item.requires_root && (
                          <span className={cx(styles.tag, styles.tagRoot)}>
                            <SafetyCertificateOutlined className={styles.tagIcon} />
                            {t('pages.config.tunables.tag.root')}
                          </span>
                        )}
                      </div>
                      <span className={styles.tunableDescription}>{item.description}</span>
                    </div>
                    <div className={styles.tunableValueBlock}>
                      <span className={styles.tunableValueLabel}>
                        {t('pages.config.tunables.currentValue')}
                      </span>
                      <span
                        className={cx(
                          styles.tunableValue,
                          !hasValue && styles.tunableValueEmpty,
                        )}
                      >
                        {hasValue ? value : t('pages.config.tunables.noValue')}
                      </span>
                    </div>
                  </div>
                </ContextMenu>
              );
            })}
          </div>
        )}
      </SurfaceCard>
    </div>
  );
}

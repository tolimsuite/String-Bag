import { PageHeader, PillTabs, Reveal } from '@/components';
import { useTranslation } from '@/locales';
import { isTauriRuntime } from '@/requests';
import { Alert } from 'antd';
import { useState } from 'react';
import type { ReactElement } from 'react';

import { HttpPanel } from './components/http-panel';
import { ToolCard } from './components/tool-card';
import { ToolIcon } from './components/tool-icon';
import {
  getCategoryCommandCount,
  getToolsByCategory,
  TOOL_CATEGORIES,
  TOTAL_TOOL_COMMANDS,
  type ToolCategoryId,
} from './model';
import useStyles from './style';

export default function ToolsPage(): ReactElement {
  const t = useTranslation();
  const { styles } = useStyles();
  const [category, setCategory] = useState<ToolCategoryId>('diagnostics');
  const activeCategory =
    TOOL_CATEGORIES.find((item) => item.id === category) ?? TOOL_CATEGORIES[0];
  const tools = getToolsByCategory(category);
  const commandCount = getCategoryCommandCount(category);
  const desktop = isTauriRuntime();

  return (
    <div className={styles.page}>
      <div className={styles.headerBlock}>
        <PageHeader
          title={t('pages.tools.title')}
          actions={
            <span className={styles.countBadge}>
              {t('pages.tools.badge', { count: TOTAL_TOOL_COMMANDS })}
            </span>
          }
        />
        <p className={styles.lead}>{t('pages.tools.lead')}</p>
      </div>

      {!desktop && (
        <Alert
          className={styles.offlineBanner}
          type="info"
          showIcon
          title={t('pages.tools.offlineNotice')}
        />
      )}

      <div className={styles.tabsWrap}>
        <PillTabs
          stretch
          ariaLabel={t('pages.tools.tabsLabel')}
          value={category}
          onChange={setCategory}
          options={TOOL_CATEGORIES.map((item) => ({
            key: item.id,
            label: t(item.labelKey),
            icon: <ToolIcon name={item.icon} />,
          }))}
        />
      </div>

      <Reveal key={category} className={styles.categoryContent} y={10} duration={0.35}>
        <div className={styles.categoryBar}>
          <span className={styles.categoryDesc}>{t(activeCategory.descriptionKey)}</span>
          <span className={styles.categoryCount}>
            {t('pages.tools.category.count', { count: commandCount })}
          </span>
        </div>
        <div className={styles.grid}>
          {category === 'network' && <HttpPanel />}
          {tools.map((tool) => (
            <ToolCard key={tool.id} tool={tool} />
          ))}
        </div>
      </Reveal>
    </div>
  );
}

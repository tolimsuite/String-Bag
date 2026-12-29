import type { ReactElement, ReactNode } from 'react';

import useStyles from '../style';

export interface TimelineStep {
  key: string;
  title: ReactNode;
  detail?: string;
  pills?: string[];
  time?: string | null;
  timeTone?: 'default' | 'success' | 'danger';
  active?: boolean;
}

interface DetailTimelineProps {
  steps: TimelineStep[];
}

export function DetailTimeline({ steps }: DetailTimelineProps): ReactElement {
  const { styles, cx } = useStyles();
  return (
    <div className={styles.timeline}>
      {steps.map((step, index) => (
        <div key={step.key} className={styles.timelineStep}>
          <div className={styles.timelineRail}>
            <span className={cx(styles.timelineDot, step.active && styles.timelineDotActive)} />
            {index < steps.length - 1 && <span className={styles.timelineLine} />}
          </div>
          <div className={styles.timelineContent}>
            <div className={styles.timelineTitle}>{step.title}</div>
            {step.detail && <div className={styles.timelineDetail}>{step.detail}</div>}
            {step.pills && step.pills.length > 0 && (
              <div className={styles.timelinePills}>
                {step.pills.map((pill) => (
                  <span key={pill} className={styles.timelinePill}>
                    {pill}
                  </span>
                ))}
              </div>
            )}
          </div>
          {step.time && (
            <span
              className={cx(
                styles.timelineTime,
                step.timeTone === 'success' && styles.timelineTimeSuccess,
                step.timeTone === 'danger' && styles.timelineTimeDanger,
              )}
            >
              {step.time}
            </span>
          )}
        </div>
      ))}
    </div>
  );
}

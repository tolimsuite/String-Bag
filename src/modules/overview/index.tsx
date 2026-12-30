import { Reveal } from '@/components';
import { useEffect, useRef, useState } from 'react';
import type { ReactElement } from 'react';

import { ActivityCard } from './components/activity-card';
import { ConfigCard } from './components/config-card';
import { LocalIpCard } from './components/local-ip-card';
import { MemoryCard } from './components/memory-card';
import { OnboardingModal } from './components/onboarding-modal';
import { PolicyCard } from './components/policy-card';
import { ServiceStatusCard } from './components/service-status-card';
import { StatusCard } from './components/status-card';
import { TrafficCard } from './components/traffic-card';
import { useCongestionDemo } from './hooks/use-congestion-demo';
import { useOverview } from './hooks/use-overview';
import { useServiceHealth } from './hooks/use-service-health';
import { useTuningSummary } from './hooks/use-tuning-summary';
import useStyles from './style';

const ONBOARDED_KEY = 'string-bag.onboarded';

export default function OverviewPage(): ReactElement {
  const { styles } = useStyles();
  const {
    snapshot,
    connected,
    toggling,
    elevating,
    toggleAcceleration,
    elevateAcceleration,
    upload,
    download,
  } = useOverview();
  const services = useServiceHealth();
  const { summary, loading: tuningLoading, reload: reloadTuning } = useTuningSummary();
  const congestion = useCongestionDemo();
  const trafficAvailable = snapshot?.traffic != null;
  const [onboardingOpen, setOnboardingOpen] = useState(false);
  const onboardingChecked = useRef(false);

  useEffect(() => {
    if (!snapshot || onboardingChecked.current) {
      return;
    }
    onboardingChecked.current = true;
    const onboarded = window.localStorage.getItem(ONBOARDED_KEY) === '1';
    if (!onboarded && !snapshot.acceleration.active) {
      setOnboardingOpen(true);
    }
  }, [snapshot]);

  const dismissOnboarding = () => {
    window.localStorage.setItem(ONBOARDED_KEY, '1');
    setOnboardingOpen(false);
  };

  const startFromOnboarding = () => {
    window.localStorage.setItem(ONBOARDED_KEY, '1');
    void toggleAcceleration().then((result) => {
      if (!result.error) {
        setOnboardingOpen(false);
      }
    });
  };

  return (
    <div className={styles.page}>
      <Reveal className={styles.rowTop}>
        <StatusCard
          snapshot={snapshot}
          connected={connected}
          toggling={toggling}
          elevating={elevating}
          onToggleAcceleration={toggleAcceleration}
          onElevate={elevateAcceleration}
        />
        <TrafficCard direction="up" series={upload} available={trafficAvailable} />
        <TrafficCard direction="down" series={download} available={trafficAvailable} />
      </Reveal>

      <Reveal className={styles.rowMiddle} delay={0.06}>
        <LocalIpCard ip={snapshot?.local_ip ?? null} />
        <ConfigCard
          platform={snapshot?.platform ?? null}
          summary={summary}
          loading={tuningLoading}
          onReload={() => void reloadTuning()}
        />
        <ServiceStatusCard services={services} />
        <MemoryCard memory={snapshot?.memory ?? null} />
      </Reveal>

      <Reveal className={styles.rowBottom} delay={0.12}>
        <ActivityCard
          pool={snapshot?.pool ?? null}
          requestsTotal={snapshot?.requests_total ?? 0}
          dnsQueriesTotal={snapshot?.dns_queries_total ?? 0}
          recentRequests={snapshot?.recent_requests ?? []}
          recentDnsQueries={snapshot?.recent_dns_queries ?? []}
        />
        <PolicyCard demos={congestion} />
      </Reveal>

      <OnboardingModal
        open={onboardingOpen}
        starting={toggling}
        onStart={startFromOnboarding}
        onLater={dismissOnboarding}
      />
    </div>
  );
}

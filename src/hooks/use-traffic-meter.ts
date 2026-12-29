import {
  createTrafficSeries,
  nextTrafficSeries,
  type TrafficCounters,
  type TrafficSeries,
} from '@/utils';
import { useCallback, useRef, useState } from 'react';

interface TrafficTracker {
  previous: TrafficCounters | null;
  previousTime: number;
  upload: TrafficSeries;
  download: TrafficSeries;
}

export function useTrafficMeter() {
  const [upload, setUpload] = useState<TrafficSeries>(createTrafficSeries);
  const [download, setDownload] = useState<TrafficSeries>(createTrafficSeries);
  const trackerRef = useRef<TrafficTracker | null>(null);

  if (!trackerRef.current) {
    trackerRef.current = {
      previous: null,
      previousTime: 0,
      upload: createTrafficSeries(),
      download: createTrafficSeries(),
    };
  }

  const push = useCallback((traffic: TrafficCounters | null) => {
    const tracker = trackerRef.current;
    if (!tracker || !traffic) {
      return;
    }
    const now = performance.now();
    if (tracker.previous) {
      const elapsed = Math.max((now - tracker.previousTime) / 1000, 0.001);
      const downloadDelta = Math.max(
        traffic.received_bytes - tracker.previous.received_bytes,
        0,
      );
      const uploadDelta = Math.max(
        traffic.transmitted_bytes - tracker.previous.transmitted_bytes,
        0,
      );
      tracker.download = nextTrafficSeries(
        tracker.download,
        downloadDelta / elapsed,
        tracker.download.total + downloadDelta,
      );
      tracker.upload = nextTrafficSeries(
        tracker.upload,
        uploadDelta / elapsed,
        tracker.upload.total + uploadDelta,
      );
      setDownload(tracker.download);
      setUpload(tracker.upload);
    }
    tracker.previous = traffic;
    tracker.previousTime = now;
  }, []);

  return { upload, download, push };
}

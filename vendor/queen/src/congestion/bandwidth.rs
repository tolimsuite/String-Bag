#[derive(Debug, Clone)]
pub struct BandwidthEstimator {
    samples: Vec<f64>,
    window_size: usize,
    max_bw: f64,
    smoothed_bw: f64,
}

impl BandwidthEstimator {
    pub fn new(window_size: usize) -> Self {
        BandwidthEstimator {
            samples: Vec::new(),
            window_size,
            max_bw: 0.0,
            smoothed_bw: 0.0,
        }
    }

    pub fn add_sample(&mut self, rate: f64) {
        self.samples.push(rate);
        if self.samples.len() > self.window_size {
            self.samples.remove(0);
        }
        self.recompute();
    }

    fn recompute(&mut self) {
        if self.samples.is_empty() {
            return;
        }
        self.max_bw = self.samples.iter().cloned().fold(0.0_f64, f64::max);
        let sum: f64 = self.samples.iter().sum();
        self.smoothed_bw = sum / self.samples.len() as f64;
    }

    pub fn max_bandwidth(&self) -> f64 {
        self.max_bw
    }

    pub fn smoothed_bandwidth(&self) -> f64 {
        self.smoothed_bw
    }

    pub fn sample_count(&self) -> usize {
        self.samples.len()
    }

    pub fn is_reliable(&self) -> bool {
        self.samples.len() >= 3
    }

    pub fn ewma(&self, alpha: f64) -> f64 {
        if self.samples.is_empty() {
            return 0.0;
        }
        let mut estimate = self.samples[0];
        for &sample in &self.samples[1..] {
            estimate = alpha * sample + (1.0 - alpha) * estimate;
        }
        estimate
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bandwidth_new() {
        let bw = BandwidthEstimator::new(10);
        assert_eq!(bw.sample_count(), 0);
        assert_eq!(bw.max_bandwidth(), 0.0);
    }

    #[test]
    fn test_bandwidth_add_sample() {
        let mut bw = BandwidthEstimator::new(10);
        bw.add_sample(100.0);
        bw.add_sample(200.0);
        bw.add_sample(150.0);
        assert_eq!(bw.sample_count(), 3);
        assert_eq!(bw.max_bandwidth(), 200.0);
        assert!((bw.smoothed_bandwidth() - 150.0).abs() < 0.01);
    }

    #[test]
    fn test_bandwidth_sliding_window() {
        let mut bw = BandwidthEstimator::new(3);
        bw.add_sample(100.0);
        bw.add_sample(200.0);
        bw.add_sample(300.0);
        bw.add_sample(400.0);
        assert_eq!(bw.sample_count(), 3);
        assert_eq!(bw.max_bandwidth(), 400.0);
        assert!((bw.smoothed_bandwidth() - 300.0).abs() < 0.01);
    }

    #[test]
    fn test_bandwidth_reliable() {
        let mut bw = BandwidthEstimator::new(10);
        assert!(!bw.is_reliable());
        bw.add_sample(100.0);
        bw.add_sample(200.0);
        assert!(!bw.is_reliable());
        bw.add_sample(150.0);
        assert!(bw.is_reliable());
    }

    #[test]
    fn test_bandwidth_ewma() {
        let mut bw = BandwidthEstimator::new(10);
        bw.add_sample(100.0);
        bw.add_sample(200.0);
        bw.add_sample(300.0);
        let ewma = bw.ewma(0.5);

        assert!((ewma - 225.0).abs() < 0.01);
    }
}

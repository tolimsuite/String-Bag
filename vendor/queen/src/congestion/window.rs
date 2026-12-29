#[derive(Debug, Clone)]
pub struct CongestionWindow {
    pub size: u32,
    pub mss: u32,
    pub min_window: u32,
    pub max_window: u32,
}

impl CongestionWindow {
    pub fn new(mss: u32, initial: u32) -> Self {
        CongestionWindow {
            size: initial,
            mss,
            min_window: mss,
            max_window: u32::MAX,
        }
    }

    pub fn increase_exponential(&mut self) {
        self.size = (self.size + self.mss).min(self.max_window);
    }

    pub fn increase_additive(&mut self) {
        let inc = (self.mss * self.mss) / self.size.max(1);
        self.size = (self.size + inc).min(self.max_window);
    }

    pub fn decrease_multiplicative(&mut self) {
        self.size = (self.size / 2).max(self.min_window);
    }

    pub fn reset(&mut self) {
        self.size = self.min_window;
    }

    pub fn set(&mut self, value: u32) {
        self.size = value.clamp(self.min_window, self.max_window);
    }

    pub fn is_min(&self) -> bool {
        self.size == self.min_window
    }

    pub fn is_max(&self) -> bool {
        self.size >= self.max_window
    }

    pub fn segments(&self) -> u32 {
        self.size / self.mss
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cwnd_new() {
        let cw = CongestionWindow::new(1460, 1460);
        assert_eq!(cw.size, 1460);
        assert_eq!(cw.segments(), 1);
    }

    #[test]
    fn test_cwnd_exponential_growth() {
        let mut cw = CongestionWindow::new(1460, 1460);
        cw.increase_exponential();
        assert_eq!(cw.size, 2920);
        cw.increase_exponential();
        assert_eq!(cw.size, 4380);
    }

    #[test]
    fn test_cwnd_additive_growth() {
        let mut cw = CongestionWindow::new(1460, 14600);
        let prev = cw.size;
        cw.increase_additive();
        assert!(cw.size > prev);
        assert!(cw.size < prev + 1460);
    }

    #[test]
    fn test_cwnd_multiplicative_decrease() {
        let mut cw = CongestionWindow::new(1460, 20000);
        cw.decrease_multiplicative();
        assert_eq!(cw.size, 10000);
    }

    #[test]
    fn test_cwnd_reset() {
        let mut cw = CongestionWindow::new(1460, 20000);
        cw.reset();
        assert_eq!(cw.size, 1460);
        assert!(cw.is_min());
    }

    #[test]
    fn test_cwnd_clamp() {
        let mut cw = CongestionWindow::new(1460, 1460);
        cw.max_window = 10000;
        cw.set(50000);
        assert_eq!(cw.size, 10000);
    }
}

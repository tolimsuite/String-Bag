use std::sync::atomic::{AtomicU32, Ordering};

pub struct ConvGenerator {
    counter: AtomicU32,
}

impl ConvGenerator {
    pub fn new(start: u32) -> Self {
        let start = if start == 0 { 1 } else { start };
        Self {
            counter: AtomicU32::new(start),
        }
    }

    pub fn next(&self) -> u32 {
        loop {
            let val = self.counter.fetch_add(1, Ordering::Relaxed);
            if val != 0 {
                return val;
            }
        }
    }
}

impl Default for ConvGenerator {
    fn default() -> Self {
        Self::new(1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sequential_unique() {
        let generator = ConvGenerator::new(1);
        let a = generator.next();
        let b = generator.next();
        let c = generator.next();
        assert_ne!(a, b);
        assert_ne!(b, c);
        assert_ne!(a, c);
    }

    #[test]
    fn test_skip_zero() {
        let generator = ConvGenerator::new(u32::MAX);
        let first = generator.next();
        assert_eq!(first, u32::MAX);
        let second = generator.next();
        assert_ne!(second, 0);
        assert!(second > 0);
    }

    #[test]
    fn test_start_from_nonzero() {
        let generator = ConvGenerator::new(0);
        let val = generator.next();
        assert_ne!(val, 0);
    }
}

pub mod adaptive;
pub mod pacer;
pub mod priority;

pub use adaptive::AdaptivePacer;
pub use pacer::{Pacer, SharedPacer};
pub use priority::{Priority, PriorityQueue};

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use std::thread;
    use std::time::{Duration, Instant};

    #[test]
    fn pacer_rejects_bad_config() {
        assert!(Pacer::new(0.0, 100.0).is_err());
        assert!(Pacer::new(100.0, -1.0).is_err());
        let pacer = Pacer::new(1000.0, 100.0).unwrap();
        assert!(pacer.acquire(101).is_err());
        assert!(!pacer.try_acquire(101));
    }

    #[test]
    fn pacer_limits_rate() {
        let pacer = Pacer::new(100_000.0, 10_000.0).unwrap();
        assert!(pacer.try_acquire(10_000));
        assert!(!pacer.try_acquire(10_000));
        assert!(!pacer.try_acquire(10_000));
        let start = Instant::now();
        pacer.acquire(10_000).unwrap();
        let elapsed = start.elapsed();
        assert!(
            elapsed >= Duration::from_millis(70),
            "等待时间过短: {elapsed:?}"
        );
    }

    #[test]
    fn pacer_delay_estimate() {
        let pacer = Pacer::new(1000.0, 100.0).unwrap();
        assert!(pacer.try_acquire(100));
        let delay = pacer.delay_for(50).unwrap();
        assert!(delay >= Duration::from_millis(45), "{delay:?}");
    }

    #[test]
    fn shared_pacer_adjusts_rate() {
        let pacer = SharedPacer::new(100_000.0, 1_000.0).unwrap();
        assert!(pacer.try_acquire(1_000));
        assert!(!pacer.try_acquire(1_000));
        pacer.set_rate(10_000_000.0, 10_000.0).unwrap();
        assert_eq!(pacer.rate(), 10_000_000.0);
        let start = Instant::now();
        pacer.acquire(1_000).unwrap();
        assert!(start.elapsed() < Duration::from_millis(100));
        assert!(pacer.set_rate(0.0, 1.0).is_err());
    }

    #[test]
    fn shared_pacer_acquire_wakes_on_rate_change() {
        let pacer = Arc::new(SharedPacer::new(1.0, 100.0).unwrap());
        assert!(pacer.try_acquire(100));
        let p2 = Arc::clone(&pacer);
        let handle = thread::spawn(move || {
            let start = Instant::now();
            p2.acquire(10).unwrap();
            start.elapsed()
        });
        thread::sleep(Duration::from_millis(30));
        pacer.set_rate(1_000_000.0, 1_000.0).unwrap();
        let elapsed = handle.join().unwrap();
        assert!(
            elapsed < Duration::from_secs(1),
            "elevated wait: {elapsed:?}"
        );
    }

    #[test]
    fn priority_queue_orders_by_priority_then_fifo() {
        let q: PriorityQueue<&'static str> = PriorityQueue::new(0);
        q.push("low-1", Priority::Low).unwrap();
        q.push("normal-1", Priority::Normal).unwrap();
        q.push("high-1", Priority::High).unwrap();
        q.push("high-2", Priority::High).unwrap();
        q.push("normal-2", Priority::Normal).unwrap();
        assert_eq!(q.len(), 5);

        assert_eq!(q.pop(), Some("high-1"));
        assert_eq!(q.pop(), Some("high-2"));
        assert_eq!(q.pop(), Some("normal-1"));
        assert_eq!(q.pop(), Some("normal-2"));
        assert_eq!(q.pop(), Some("low-1"));
        assert_eq!(q.try_pop(), None);
    }

    #[test]
    fn priority_queue_is_bounded() {
        let q: PriorityQueue<u32> = PriorityQueue::new(2);
        assert!(q.try_push(1, Priority::Normal).unwrap());
        assert!(q.try_push(2, Priority::Normal).unwrap());
        assert!(!q.try_push(3, Priority::Normal).unwrap());
        let start = Instant::now();
        assert!(
            !q.push_timeout(3, Priority::Normal, Duration::from_millis(30))
                .unwrap()
        );
        assert!(start.elapsed() >= Duration::from_millis(20));

        let popped = q.pop().unwrap();
        assert_eq!(popped, 1);
        assert!(q.try_push(3, Priority::High).unwrap());
    }

    #[test]
    fn priority_queue_wakes_and_closes() {
        let q = Arc::new(PriorityQueue::<u32>::new(0));
        let q2 = Arc::clone(&q);
        let producer = thread::spawn(move || {
            thread::sleep(Duration::from_millis(20));
            q2.push(7, Priority::High).unwrap();
        });
        let item = q.pop();
        producer.join().unwrap();
        assert_eq!(item, Some(7));

        q.close();
        assert!(q.is_closed());
        assert!(q.push(8, Priority::Low).is_err());
        assert_eq!(q.pop(), None);
        assert_eq!(q.pop_timeout(Duration::from_millis(10)).unwrap(), None);
    }
}

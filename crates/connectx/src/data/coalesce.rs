use std::collections::HashMap;
use std::hash::Hash;
use std::sync::{Arc, Condvar, Mutex};

use crate::error::{Error, Result};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Coalesced<V> {
    pub value: V,

    pub shared: bool,
}

enum FlightState<V> {
    Pending,
    Done(Result<V>),
}

struct Flight<V> {
    state: Mutex<FlightState<V>>,
    condvar: Condvar,
}

pub struct Coalescer<K, V> {
    flights: Mutex<HashMap<K, Arc<Flight<V>>>>,
}

impl<K, V> Default for Coalescer<K, V> {
    fn default() -> Self {
        Self {
            flights: Mutex::new(HashMap::new()),
        }
    }
}

impl<K, V> std::fmt::Debug for Coalescer<K, V> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Coalescer").finish_non_exhaustive()
    }
}

impl<K: Eq + Hash + Clone, V: Clone> Coalescer<K, V> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn in_flight(&self) -> usize {
        self.flights.lock().unwrap_or_else(|e| e.into_inner()).len()
    }

    pub fn execute<F>(&self, key: K, f: F) -> Result<Coalesced<V>>
    where
        F: FnOnce() -> Result<V>,
    {
        let (flight, is_leader) = {
            let mut flights = self.flights.lock().unwrap_or_else(|e| e.into_inner());
            match flights.get(&key) {
                Some(existing) => (Arc::clone(existing), false),
                None => {
                    let flight = Arc::new(Flight {
                        state: Mutex::new(FlightState::Pending),
                        condvar: Condvar::new(),
                    });
                    flights.insert(key.clone(), Arc::clone(&flight));
                    (flight, true)
                }
            }
        };

        if is_leader {
            let result = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
                Ok(result) => result,
                Err(_) => Err(Error::Other("合并请求执行时发生 panic".into())),
            };
            {
                let mut state = flight.state.lock().unwrap_or_else(|e| e.into_inner());
                *state = FlightState::Done(result.clone());
                flight.condvar.notify_all();
            }

            {
                let mut flights = self.flights.lock().unwrap_or_else(|e| e.into_inner());
                flights.remove(&key);
            }
            result.map(|value| Coalesced {
                value,
                shared: false,
            })
        } else {
            let mut state = flight.state.lock().unwrap_or_else(|e| e.into_inner());
            loop {
                match &*state {
                    FlightState::Pending => {
                        state = flight
                            .condvar
                            .wait(state)
                            .unwrap_or_else(|e| e.into_inner());
                    }
                    FlightState::Done(result) => {
                        return result.clone().map(|value| Coalesced {
                            value,
                            shared: true,
                        });
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Barrier;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::thread;
    use std::time::Duration;

    #[test]
    fn sequential_calls_execute_separately() {
        let c: Coalescer<String, u32> = Coalescer::new();
        let runs = AtomicUsize::new(0);
        for _ in 0..3 {
            let out = c
                .execute("k".into(), || {
                    runs.fetch_add(1, Ordering::SeqCst);
                    Ok(7)
                })
                .unwrap();
            assert_eq!(out.value, 7);
            assert!(!out.shared);
        }
        assert_eq!(runs.load(Ordering::SeqCst), 3);
        assert_eq!(c.in_flight(), 0);
    }

    #[test]
    fn concurrent_calls_share_single_execution() {
        let c: Arc<Coalescer<String, u32>> = Arc::new(Coalescer::new());
        let runs = Arc::new(AtomicUsize::new(0));
        let barrier = Arc::new(Barrier::new(6));
        let mut handles = Vec::new();
        for _ in 0..6 {
            let c = Arc::clone(&c);
            let runs = Arc::clone(&runs);
            let barrier = Arc::clone(&barrier);
            handles.push(thread::spawn(move || {
                barrier.wait();
                let out = c
                    .execute("same-key".into(), || {
                        runs.fetch_add(1, Ordering::SeqCst);
                        thread::sleep(Duration::from_millis(80));
                        Ok(42)
                    })
                    .unwrap();
                (out.value, out.shared)
            }));
        }
        let results: Vec<(u32, bool)> = handles.into_iter().map(|h| h.join().unwrap()).collect();
        assert_eq!(runs.load(Ordering::SeqCst), 1, "只应真正执行一次");
        assert!(results.iter().all(|(v, _)| *v == 42));
        let shared_count = results.iter().filter(|(_, shared)| *shared).count();
        assert_eq!(shared_count, 5);
        assert_eq!(c.in_flight(), 0);
    }

    #[test]
    fn distinct_keys_execute_independently() {
        let c: Arc<Coalescer<String, String>> = Arc::new(Coalescer::new());
        let runs = Arc::new(AtomicUsize::new(0));
        let barrier = Arc::new(Barrier::new(2));
        let mut handles = Vec::new();
        for key in ["a", "b"] {
            let c = Arc::clone(&c);
            let runs = Arc::clone(&runs);
            let barrier = Arc::clone(&barrier);
            handles.push(thread::spawn(move || {
                barrier.wait();
                c.execute(key.into(), || {
                    runs.fetch_add(1, Ordering::SeqCst);
                    thread::sleep(Duration::from_millis(30));
                    Ok(format!("value-{key}"))
                })
                .unwrap()
                .value
            }));
        }
        let mut values: Vec<String> = handles.into_iter().map(|h| h.join().unwrap()).collect();
        values.sort();
        assert_eq!(values, vec!["value-a", "value-b"]);
        assert_eq!(runs.load(Ordering::SeqCst), 2);
    }

    #[test]
    fn error_is_shared_with_followers() {
        let c: Arc<Coalescer<String, u32>> = Arc::new(Coalescer::new());
        let runs = Arc::new(AtomicUsize::new(0));
        let barrier = Arc::new(Barrier::new(3));
        let mut handles = Vec::new();
        for _ in 0..3 {
            let c = Arc::clone(&c);
            let runs = Arc::clone(&runs);
            let barrier = Arc::clone(&barrier);
            handles.push(thread::spawn(move || {
                barrier.wait();
                c.execute("err".into(), || {
                    runs.fetch_add(1, Ordering::SeqCst);
                    thread::sleep(Duration::from_millis(50));
                    Err(Error::Protocol("boom".into()))
                })
            }));
        }
        let results: Vec<_> = handles.into_iter().map(|h| h.join().unwrap()).collect();
        assert_eq!(runs.load(Ordering::SeqCst), 1);
        for r in results {
            assert!(matches!(r.unwrap_err(), Error::Protocol(_)));
        }
        assert_eq!(c.in_flight(), 0);
    }

    #[test]
    fn panic_is_converted_to_error_and_cleans_up() {
        let c: Arc<Coalescer<String, u32>> = Arc::new(Coalescer::new());
        let c2 = Arc::clone(&c);
        let result = thread::spawn(move || {
            c2.execute("panic-key".into(), || -> Result<u32> { panic!("boom") })
        })
        .join()
        .unwrap();
        assert!(matches!(result.unwrap_err(), Error::Other(_)));
        assert_eq!(c.in_flight(), 0);

        let out = c.execute("panic-key".into(), || Ok(5)).unwrap();
        assert_eq!(
            out,
            Coalesced {
                value: 5,
                shared: false
            }
        );
    }

    #[test]
    fn key_can_be_reused_after_completion() {
        let c: Coalescer<&'static str, u32> = Coalescer::new();
        let a = c.execute("k", || Ok(1)).unwrap();
        let b = c.execute("k", || Ok(2)).unwrap();
        assert_eq!(a.value, 1);
        assert_eq!(b.value, 2);
        assert!(!b.shared);
    }
}

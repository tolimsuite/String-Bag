use std::collections::{HashMap, VecDeque};

#[derive(Debug)]
struct Flow<T> {
    quantum: usize,
    deficit: isize,
    queue: VecDeque<(T, usize)>,
}

#[derive(Debug)]
pub struct DeficitRoundRobin<T> {
    order: Vec<String>,
    flows: HashMap<String, Flow<T>>,
    cursor: usize,
    active: Option<String>,
}

impl<T> Default for DeficitRoundRobin<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> DeficitRoundRobin<T> {
    pub fn new() -> Self {
        Self {
            order: Vec::new(),
            flows: HashMap::new(),
            cursor: 0,
            active: None,
        }
    }

    pub fn add_flow(&mut self, name: &str, quantum: usize) -> bool {
        if self.flows.contains_key(name) {
            return false;
        }
        self.flows.insert(
            name.to_string(),
            Flow {
                quantum: quantum.max(1),
                deficit: 0,
                queue: VecDeque::new(),
            },
        );
        self.order.push(name.to_string());
        true
    }

    pub fn remove_flow(&mut self, name: &str) -> Vec<T> {
        let Some(flow) = self.flows.remove(name) else {
            return Vec::new();
        };
        if let Some(pos) = self.order.iter().position(|n| n == name) {
            self.order.remove(pos);
            if self.order.is_empty() {
                self.cursor = 0;
            } else if pos < self.cursor {
                self.cursor -= 1;
            }
            if self.cursor >= self.order.len() {
                self.cursor = 0;
            }
        }
        if self.active.as_deref() == Some(name) {
            self.active = None;
        }
        flow.queue.into_iter().map(|(item, _)| item).collect()
    }

    pub fn set_quantum(&mut self, name: &str, quantum: usize) -> bool {
        match self.flows.get_mut(name) {
            Some(flow) => {
                flow.quantum = quantum.max(1);
                true
            }
            None => false,
        }
    }

    pub fn enqueue(&mut self, flow: &str, item: T, cost: usize) -> bool {
        match self.flows.get_mut(flow) {
            Some(f) => {
                f.queue.push_back((item, cost.max(1)));
                true
            }
            None => false,
        }
    }

    pub fn dequeue(&mut self) -> Option<(String, T)> {
        if self.order.is_empty() {
            return None;
        }
        loop {
            if let Some(name) = self.active.clone() {
                let flow = self.flows.get_mut(&name).expect("活跃流必须存在");
                if let Some(&(_, cost)) = flow.queue.front()
                    && flow.deficit >= cost as isize
                {
                    flow.deficit -= cost as isize;
                    let (item, _) = flow.queue.pop_front().expect("已检查非空");
                    return Some((name, item));
                }
                if flow.queue.is_empty() {
                    flow.deficit = 0;
                }
                self.active = None;
            }

            if self.flows.values().all(|f| f.queue.is_empty()) {
                return None;
            }
            let name = self.order[self.cursor].clone();
            self.cursor = (self.cursor + 1) % self.order.len();
            let flow = self.flows.get_mut(&name).expect("order 与 flows 必须一致");
            if flow.queue.is_empty() {
                flow.deficit = 0;
                continue;
            }
            flow.deficit += flow.quantum as isize;
            if let Some(&(_, cost)) = flow.queue.front()
                && flow.deficit >= cost as isize
            {
                flow.deficit -= cost as isize;
                let (item, _) = flow.queue.pop_front().expect("已检查非空");
                if flow.queue.is_empty() {
                    flow.deficit = 0;
                    self.active = None;
                } else {
                    self.active = Some(name.clone());
                }
                return Some((name, item));
            }
        }
    }

    pub fn len(&self) -> usize {
        self.flows.values().map(|f| f.queue.len()).sum()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn flow_len(&self, name: &str) -> usize {
        self.flows.get(name).map_or(0, |f| f.queue.len())
    }

    pub fn deficit(&self, name: &str) -> isize {
        self.flows.get(name).map_or(0, |f| f.deficit)
    }

    pub fn flow_names(&self) -> &[String] {
        &self.order
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_flows_are_rejected() {
        let mut q: DeficitRoundRobin<u32> = DeficitRoundRobin::new();
        assert!(!q.enqueue("missing", 1, 100));
        assert!(!q.set_quantum("missing", 100));
        assert!(q.remove_flow("missing").is_empty());
        assert_eq!(q.dequeue(), None);
        assert!(q.is_empty());
    }

    #[test]
    fn duplicate_flow_is_rejected() {
        let mut q: DeficitRoundRobin<u32> = DeficitRoundRobin::new();
        assert!(q.add_flow("a", 100));
        assert!(!q.add_flow("a", 200));
        assert_eq!(q.flow_names(), &["a".to_string()]);
    }

    #[test]
    fn weighted_bandwidth_shares_follow_quantum() {
        let mut q = DeficitRoundRobin::new();
        q.add_flow("a", 1000);
        q.add_flow("b", 500);
        for i in 0..300 {
            q.enqueue("a", i, 100);
            q.enqueue("b", i, 100);
        }
        let mut a_count = 0usize;
        let mut b_count = 0usize;
        for _ in 0..300 {
            match q.dequeue() {
                Some((name, _)) if name == "a" => a_count += 1,
                Some((name, _)) if name == "b" => b_count += 1,
                other => panic!("意外的出队结果: {other:?}"),
            }
        }
        assert_eq!(a_count, 200);
        assert_eq!(b_count, 100);

        let mut q = DeficitRoundRobin::new();
        q.add_flow("a", 1000);
        q.add_flow("b", 500);
        for i in 0..20 {
            q.enqueue("a", i, 100);
            q.enqueue("b", i, 100);
        }
        let first_ten: Vec<String> = (0..10).map(|_| q.dequeue().unwrap().0).collect();
        assert!(first_ten.iter().all(|n| n == "a"), "{first_ten:?}");
        let next_five: Vec<String> = (0..5).map(|_| q.dequeue().unwrap().0).collect();
        assert!(next_five.iter().all(|n| n == "b"), "{next_five:?}");
        let next_ten: Vec<String> = (0..10).map(|_| q.dequeue().unwrap().0).collect();
        assert!(next_ten.iter().all(|n| n == "a"), "{next_ten:?}");
    }

    #[test]
    fn large_item_accumulates_deficit_across_rounds() {
        let mut q = DeficitRoundRobin::new();
        q.add_flow("a", 100);
        q.enqueue("a", "big", 250);

        assert_eq!(q.dequeue(), Some(("a".to_string(), "big")));
        assert_eq!(q.dequeue(), None);
    }

    #[test]
    fn empty_flows_do_not_block_other_flows() {
        let mut q = DeficitRoundRobin::new();
        q.add_flow("idle", 10_000);
        q.add_flow("busy", 100);
        q.enqueue("busy", 1, 50);
        q.enqueue("busy", 2, 50);
        assert_eq!(q.dequeue(), Some(("busy".to_string(), 1)));
        assert_eq!(q.dequeue(), Some(("busy".to_string(), 2)));
        assert_eq!(q.dequeue(), None);
    }

    #[test]
    fn fifo_order_within_flow_is_preserved() {
        let mut q = DeficitRoundRobin::new();
        q.add_flow("a", 1000);
        for i in 0..10 {
            q.enqueue("a", i, 100);
        }
        let out: Vec<u32> = std::iter::from_fn(|| q.dequeue().map(|(_, v)| v)).collect();
        assert_eq!(out, (0..10).collect::<Vec<_>>());
    }

    #[test]
    fn remove_flow_returns_pending_items_and_keeps_scheduler_consistent() {
        let mut q = DeficitRoundRobin::new();
        q.add_flow("a", 100);
        q.add_flow("b", 100);
        q.add_flow("c", 100);
        q.enqueue("a", 1, 10);
        q.enqueue("b", 2, 10);
        q.enqueue("c", 3, 10);
        assert_eq!(q.dequeue(), Some(("a".to_string(), 1)));
        let removed = q.remove_flow("b");
        assert_eq!(removed, vec![2]);
        assert_eq!(q.len(), 1);
        assert_eq!(q.dequeue(), Some(("c".to_string(), 3)));
        assert_eq!(q.dequeue(), None);
    }

    #[test]
    fn set_quantum_changes_weight() {
        let mut q = DeficitRoundRobin::new();
        q.add_flow("a", 100);
        assert!(q.set_quantum("a", 300));
        for i in 0..10 {
            q.enqueue("a", i, 100);
        }

        while q.dequeue().is_some() {}
        q.add_flow("b", 100);
        for i in 0..60 {
            q.enqueue("a", i, 100);
            q.enqueue("b", i, 100);
        }
        let mut a = 0;
        let mut b = 0;
        for _ in 0..80 {
            match q.dequeue().unwrap().0.as_str() {
                "a" => a += 1,
                "b" => b += 1,
                _ => unreachable!(),
            }
        }
        assert_eq!(a, 60);
        assert_eq!(b, 20);
    }
}

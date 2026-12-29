use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use hive::algorithm::{AdaptiveConfig, ControlState, DeliverySample};
use hive::qos::{AdaptivePacer, Pacer, Priority, PriorityQueue, SharedPacer};

fn state_name(state: ControlState) -> &'static str {
    match state {
        ControlState::Startup => "startup",
        ControlState::Steady => "steady",
        ControlState::Probe => "probe",
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PacerReport {
    pub rate: f64,
    pub burst: f64,
    pub first_try: bool,
    pub second_try: bool,
    pub delay_ms: f64,
    pub acquire_ok: bool,
    pub acquire_elapsed_ms: f64,
    pub zero_acquire_ok: bool,
    pub available_after: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SharedPacerReport {
    pub initial_rate: f64,
    pub initial_burst: f64,
    pub initial_try: bool,
    pub initial_second_try: bool,
    pub updated_rate: f64,
    pub updated_burst: f64,
    pub delay_ms: f64,
    pub acquire_ok: bool,
    pub acquire_elapsed_ms: f64,
    pub zero_acquire_ok: bool,
    pub invalid_rate_rejected: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PriorityReport {
    pub unbounded_capacity: usize,
    pub unbounded_order: Vec<String>,
    pub try_pop_empty: Option<String>,
    pub bounded_capacity: usize,
    pub bounded_full: bool,
    pub timeout_push_accepted: bool,
    pub popped_after_timeout: Option<String>,
    pub push_after_pop: bool,
    pub timeout_pop_high: Option<String>,
    pub closed_flag: bool,
    pub closed_rejects_push: bool,
    pub closed_pop_existing: Option<String>,
    pub closed_pop_after_drain: Option<String>,
    pub pop_timeout_on_closed: Option<String>,
    pub len_after_close: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AdaptivePacerReport {
    pub initial_rate: f64,
    pub rate_after_first: f64,
    pub pacing_rate_after_sample: f64,
    pub pacer_rate_after_sample: f64,
    pub pacer_burst_after_sample: f64,
    pub state_after_first: String,
    pub pacing_rate_after_second: f64,
    pub state_after_second: String,
    pub rate_after_loss: f64,
    pub state_after_loss: String,
    pub try_acquire_ok: bool,
    pub acquire_ok: bool,
    pub zero_acquire_ok: bool,
    pub oversized_rejected: bool,
    pub final_rate: f64,
    pub final_pacing_rate: f64,
    pub final_state: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct QosSelfTest {
    pub pacer: PacerReport,
    pub shared_pacer: SharedPacerReport,
    pub priority: PriorityReport,
    pub adaptive_pacer: AdaptivePacerReport,
    pub ready: bool,
}

pub fn qos_pacer_demo_impl(rate: f64, burst: f64, chunk: u64) -> Result<PacerReport, String> {
    let pacer = Pacer::new(rate, burst).map_err(|e| format!("创建 Pacer 失败: {e}"))?;
    let first_try = pacer.try_acquire(chunk);
    let second_try = pacer.try_acquire(chunk);
    let delay_ms = pacer
        .delay_for(chunk)
        .map(|d| d.as_secs_f64() * 1000.0)
        .map_err(|e| format!("计算限速延迟失败: {e}"))?;
    let started = Instant::now();
    pacer
        .acquire(chunk)
        .map_err(|e| format!("Pacer 限速申请失败: {e}"))?;
    let acquire_elapsed_ms = started.elapsed().as_secs_f64() * 1000.0;
    let zero_acquire_ok = pacer.acquire(0).is_ok();
    let available_after = pacer.available();
    Ok(PacerReport {
        rate,
        burst,
        first_try,
        second_try,
        delay_ms,
        acquire_ok: true,
        acquire_elapsed_ms,
        zero_acquire_ok,
        available_after,
    })
}

pub fn qos_shared_pacer_demo_impl(
    initial_rate: f64,
    initial_burst: f64,
    new_rate: f64,
    new_burst: f64,
    chunk: u64,
) -> Result<SharedPacerReport, String> {
    let pacer = SharedPacer::new(initial_rate, initial_burst)
        .map_err(|e| format!("创建 SharedPacer 失败: {e}"))?;
    let rate = pacer.rate();
    let burst = pacer.burst();
    let initial_try = pacer.try_acquire(chunk);
    let initial_second_try = pacer.try_acquire(chunk);
    pacer
        .set_rate(new_rate, new_burst)
        .map_err(|e| format!("调整 SharedPacer 速率失败: {e}"))?;
    let updated_rate = pacer.rate();
    let updated_burst = pacer.burst();
    let delay_ms = pacer
        .delay_for(chunk)
        .map(|d| d.as_secs_f64() * 1000.0)
        .map_err(|e| format!("计算 SharedPacer 延迟失败: {e}"))?;
    let started = Instant::now();
    pacer
        .acquire(chunk)
        .map_err(|e| format!("SharedPacer 限速申请失败: {e}"))?;
    let acquire_elapsed_ms = started.elapsed().as_secs_f64() * 1000.0;
    let zero_acquire_ok = pacer.acquire(0).is_ok();
    let invalid_rate_rejected = pacer.set_rate(0.0, new_burst).is_err();
    Ok(SharedPacerReport {
        initial_rate: rate,
        initial_burst: burst,
        initial_try,
        initial_second_try,
        updated_rate,
        updated_burst,
        delay_ms,
        acquire_ok: true,
        acquire_elapsed_ms,
        zero_acquire_ok,
        invalid_rate_rejected,
    })
}

pub fn qos_priority_demo_impl() -> Result<PriorityReport, String> {
    let unbounded: PriorityQueue<String> = PriorityQueue::new(0);
    let unbounded_capacity = unbounded.capacity();
    unbounded
        .push("low-1".to_string(), Priority::Low)
        .map_err(|e| e.to_string())?;
    unbounded
        .push("normal-1".to_string(), Priority::Normal)
        .map_err(|e| e.to_string())?;
    unbounded
        .push("high-1".to_string(), Priority::High)
        .map_err(|e| e.to_string())?;
    if !unbounded
        .try_push("high-2".to_string(), Priority::High)
        .map_err(|e| e.to_string())?
    {
        return Err("无界队列意外拒绝入队".into());
    }
    unbounded
        .push("normal-2".to_string(), Priority::Normal)
        .map_err(|e| e.to_string())?;
    unbounded
        .push("low-2".to_string(), Priority::Low)
        .map_err(|e| e.to_string())?;
    let mut unbounded_order = Vec::new();
    while let Some(item) = unbounded.try_pop() {
        unbounded_order.push(item);
    }
    let try_pop_empty = unbounded.try_pop();

    let bounded: PriorityQueue<String> = PriorityQueue::new(2);
    let bounded_capacity = bounded.capacity();
    if !bounded
        .try_push("a".to_string(), Priority::Normal)
        .map_err(|e| e.to_string())?
        || !bounded
            .try_push("b".to_string(), Priority::Normal)
            .map_err(|e| e.to_string())?
    {
        return Err("有界队列初始入队失败".into());
    }
    let bounded_full = !bounded
        .try_push("c".to_string(), Priority::Normal)
        .map_err(|e| e.to_string())?;
    let timeout_push_accepted = bounded
        .push_timeout("c".to_string(), Priority::Normal, Duration::from_millis(5))
        .map_err(|e| e.to_string())?;
    let popped_after_timeout = bounded
        .pop_timeout(Duration::from_millis(100))
        .unwrap_or(None);
    let push_after_pop = bounded
        .try_push("c".to_string(), Priority::High)
        .map_err(|e| e.to_string())?;
    let timeout_pop_high = bounded.pop_timeout(Duration::from_secs(1)).unwrap_or(None);
    let _ = bounded.try_pop();
    bounded
        .push("last".to_string(), Priority::Normal)
        .map_err(|e| e.to_string())?;
    bounded.close();
    let closed_flag = bounded.is_closed();
    let closed_rejects_push = bounded.try_push("x".to_string(), Priority::High).is_err();
    let closed_pop_existing = bounded.pop();
    let closed_pop_after_drain = bounded.pop();
    let pop_timeout_on_closed = bounded
        .pop_timeout(Duration::from_millis(10))
        .map_err(|e| e.to_string())?;
    let len_after_close = bounded.len();

    Ok(PriorityReport {
        unbounded_capacity,
        unbounded_order,
        try_pop_empty,
        bounded_capacity,
        bounded_full,
        timeout_push_accepted,
        popped_after_timeout,
        push_after_pop,
        timeout_pop_high,
        closed_flag,
        closed_rejects_push,
        closed_pop_existing,
        closed_pop_after_drain,
        pop_timeout_on_closed,
        len_after_close,
    })
}

pub fn qos_adaptive_pacer_demo_impl() -> Result<AdaptivePacerReport, String> {
    let mut config = AdaptiveConfig::new(100_000.0);
    config.plateau_rounds = 1;
    let pacer = AdaptivePacer::new(config).map_err(|e| format!("创建 AdaptivePacer 失败: {e}"))?;
    let initial_rate = pacer.rate();
    let t0 = Instant::now();

    let rate_after_first = pacer
        .on_sample_at(
            DeliverySample::new(
                200_000,
                Duration::from_millis(100),
                Duration::from_millis(10),
            ),
            t0,
        )
        .map_err(|e| e.to_string())?;
    let pacing_rate_after_sample = pacer.pacing_rate();
    let pacer_rate_after_sample = pacer.pacer().rate();
    let pacer_burst_after_sample = pacer.pacer().burst();
    let state_after_first = state_name(pacer.state()).to_string();

    let _ = pacer
        .on_sample_at(
            DeliverySample::new(
                200_000,
                Duration::from_millis(100),
                Duration::from_millis(10),
            ),
            t0 + Duration::from_millis(20),
        )
        .map_err(|e| e.to_string())?;
    let pacing_rate_after_second = pacer.pacing_rate();
    let state_after_second = state_name(pacer.state()).to_string();

    let rate_after_loss = pacer
        .on_sample_at(
            DeliverySample::loss_signal(Duration::from_millis(10)),
            t0 + Duration::from_millis(40),
        )
        .map_err(|e| e.to_string())?;
    let state_after_loss = state_name(pacer.state()).to_string();

    let try_acquire_ok = pacer.try_acquire(16_384);
    let acquire_ok = pacer.acquire(1024).is_ok();
    let zero_acquire_ok = pacer.acquire(0).is_ok();
    let oversized_rejected = pacer.acquire(10 * 1024 * 1024).is_err();

    Ok(AdaptivePacerReport {
        initial_rate,
        rate_after_first,
        pacing_rate_after_sample,
        pacer_rate_after_sample,
        pacer_burst_after_sample,
        state_after_first,
        pacing_rate_after_second,
        state_after_second,
        rate_after_loss,
        state_after_loss,
        try_acquire_ok,
        acquire_ok,
        zero_acquire_ok,
        oversized_rejected,
        final_rate: pacer.rate(),
        final_pacing_rate: pacer.pacing_rate(),
        final_state: state_name(pacer.state()).to_string(),
    })
}

pub fn qos_self_test_impl() -> Result<QosSelfTest, String> {
    let pacer = qos_pacer_demo_impl(1_000_000.0, 10_000.0, 10_000)?;
    let shared_pacer =
        qos_shared_pacer_demo_impl(100_000.0, 4_000.0, 10_000_000.0, 10_000.0, 3_000)?;
    let priority = qos_priority_demo_impl()?;
    let adaptive_pacer = qos_adaptive_pacer_demo_impl()?;

    let expected_order = ["high-1", "high-2", "normal-1", "normal-2", "low-1", "low-2"];
    let priority_ok = priority
        .unbounded_order
        .iter()
        .map(String::as_str)
        .eq(expected_order)
        && priority.bounded_full
        && !priority.timeout_push_accepted
        && priority.closed_flag
        && priority.closed_rejects_push;

    let ready = pacer.first_try
        && !pacer.second_try
        && pacer.acquire_ok
        && shared_pacer.initial_try
        && !shared_pacer.initial_second_try
        && shared_pacer.acquire_ok
        && shared_pacer.invalid_rate_rejected
        && priority_ok
        && adaptive_pacer.state_after_first == "startup"
        && adaptive_pacer.state_after_second == "steady"
        && adaptive_pacer.state_after_loss == "steady"
        && adaptive_pacer.try_acquire_ok
        && adaptive_pacer.oversized_rejected;

    Ok(QosSelfTest {
        pacer,
        shared_pacer,
        priority,
        adaptive_pacer,
        ready,
    })
}

#[tauri::command]
pub fn qos_pacer_demo(
    rate: Option<f64>,
    burst: Option<f64>,
    chunk: Option<u64>,
) -> Result<PacerReport, String> {
    qos_pacer_demo_impl(
        rate.unwrap_or(100_000.0),
        burst.unwrap_or(10_000.0),
        chunk.unwrap_or(10_000),
    )
}

#[tauri::command]
pub fn qos_shared_pacer_demo(
    initial_rate: Option<f64>,
    initial_burst: Option<f64>,
    new_rate: Option<f64>,
    new_burst: Option<f64>,
    chunk: Option<u64>,
) -> Result<SharedPacerReport, String> {
    qos_shared_pacer_demo_impl(
        initial_rate.unwrap_or(100_000.0),
        initial_burst.unwrap_or(4_000.0),
        new_rate.unwrap_or(10_000_000.0),
        new_burst.unwrap_or(10_000.0),
        chunk.unwrap_or(3_000),
    )
}

#[tauri::command]
pub fn qos_priority_demo() -> Result<PriorityReport, String> {
    qos_priority_demo_impl()
}

#[tauri::command]
pub fn qos_adaptive_pacer_demo() -> Result<AdaptivePacerReport, String> {
    qos_adaptive_pacer_demo_impl()
}

#[tauri::command]
pub fn qos_self_test() -> Result<QosSelfTest, String> {
    qos_self_test_impl()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pacer_demo_enforces_rate_and_blocks() {
        let report = qos_pacer_demo_impl(1_000_000.0, 10_000.0, 10_000).unwrap();
        assert!(report.first_try);
        assert!(!report.second_try);
        assert!(report.delay_ms >= 0.0);
        assert!(report.acquire_ok);
        assert!(report.zero_acquire_ok);
        assert!(serde_json::to_value(&report).is_ok());
        assert!(qos_pacer_demo_impl(0.0, 10_000.0, 100).is_err());
        assert!(qos_pacer_demo_impl(1000.0, 100.0, 1000).is_err());
    }

    #[test]
    fn shared_pacer_demo_adjusts_rate() {
        let report =
            qos_shared_pacer_demo_impl(100_000.0, 4_000.0, 10_000_000.0, 10_000.0, 3_000).unwrap();
        assert!(report.initial_try);
        assert!(!report.initial_second_try);
        assert_eq!(report.initial_rate, 100_000.0);
        assert_eq!(report.initial_burst, 4_000.0);
        assert_eq!(report.updated_rate, 10_000_000.0);
        assert_eq!(report.updated_burst, 10_000.0);
        assert!(report.acquire_ok);
        assert!(report.zero_acquire_ok);
        assert!(report.invalid_rate_rejected);
        assert!(serde_json::to_value(&report).is_ok());
    }

    #[test]
    fn priority_demo_orders_and_closes() {
        let report = qos_priority_demo_impl().unwrap();
        assert_eq!(report.unbounded_capacity, 0);
        assert_eq!(
            report.unbounded_order,
            vec!["high-1", "high-2", "normal-1", "normal-2", "low-1", "low-2"]
        );
        assert_eq!(report.try_pop_empty, None);
        assert_eq!(report.bounded_capacity, 2);
        assert!(report.bounded_full);
        assert!(!report.timeout_push_accepted);
        assert_eq!(report.popped_after_timeout.as_deref(), Some("a"));
        assert!(report.push_after_pop);
        assert_eq!(report.timeout_pop_high.as_deref(), Some("c"));
        assert!(report.closed_flag);
        assert!(report.closed_rejects_push);
        assert_eq!(report.closed_pop_existing.as_deref(), Some("last"));
        assert_eq!(report.closed_pop_after_drain, None);
        assert_eq!(report.pop_timeout_on_closed, None);
        assert_eq!(report.len_after_close, 0);
        assert!(serde_json::to_value(&report).is_ok());
    }

    #[test]
    fn adaptive_pacer_demo_feeds_samples_and_acquires() {
        let report = qos_adaptive_pacer_demo_impl().unwrap();
        assert_eq!(report.initial_rate, 100_000.0);
        assert!(report.rate_after_first > report.initial_rate);
        assert_eq!(report.state_after_first, "startup");
        assert!((report.pacer_rate_after_sample - report.pacing_rate_after_sample).abs() < 1.0);
        assert!(report.pacer_burst_after_sample >= 16_384.0);
        assert_eq!(report.state_after_second, "steady");
        assert_eq!(report.state_after_loss, "steady");
        assert!(report.rate_after_loss < report.rate_after_first);
        assert!(report.try_acquire_ok);
        assert!(report.acquire_ok);
        assert!(report.zero_acquire_ok);
        assert!(report.oversized_rejected);
        assert!(serde_json::to_value(&report).is_ok());
    }

    #[test]
    fn qos_self_test_passes() {
        let report = qos_self_test_impl().unwrap();
        assert!(report.ready);
        assert!(serde_json::to_value(&report).is_ok());
    }
}

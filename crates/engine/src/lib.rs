pub mod actions;
mod alloc;
pub mod boost;
pub mod runtime;
pub mod state;

pub use actions::acceleration::{AccelerationInfo, BenchmarkResult, OptimizationStats};
pub use actions::overview::OverviewSnapshot;
pub use boost::{BOOST_HISTORY_POINTS, BOOST_SAMPLE_INTERVAL, BoostMonitor, BoostTelemetry};
pub use runtime::Engine;

use alloc::TrackingAllocator;

#[global_allocator]
static GLOBAL: TrackingAllocator = TrackingAllocator;

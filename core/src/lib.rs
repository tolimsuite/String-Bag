pub mod actions;
mod alloc;
pub mod state;

use alloc::TrackingAllocator;
use state::AppState;

#[global_allocator]
static GLOBAL: TrackingAllocator = TrackingAllocator;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let _ = std::hint::black_box(embassy_executor::raw::task_from_waker as *const ());
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(AppState::new())
        .invoke_handler(tauri::generate_handler![
            actions::system::system_info,
            actions::vendor::vendor_versions,
            actions::vendor::vendor_linked_versions,
            actions::vendor::vendor_self_check,
            actions::vendor::nest_versions,
            actions::vendor::nest_extended,
            actions::vendor::trochilus_xtcp,
            actions::vendor::queen_extended,
            actions::vendor::queen_congestion_algorithms,
            actions::vendor::queen_congestion_demo,
            actions::vendor::queen_quic_vendors,
            actions::vendor::queen_kcp_demo,
            actions::vendor::trochilus_echo,
            actions::tuning::list_tunables,
            actions::tuning::tuning_snapshot,
            actions::tuning::tuning_profiles,
            actions::tuning::apply_profile,
            actions::tuning::restore_snapshot,
            actions::tuning::save_snapshot_file,
            actions::tuning::load_snapshot_file,
            actions::diagnostics::tcp_probe,
            actions::diagnostics::loopback_throughput,
            actions::diagnostics::default_gateway,
            actions::diagnostics::resolve_target,
            actions::diagnostics::connect_latency,
            actions::algorithm::rtt_estimate,
            actions::algorithm::bandwidth_estimate,
            actions::algorithm::adaptive_control_report,
            actions::algorithm::adaptive_window_demo,
            actions::algorithm::drr_demo,
            actions::algorithm::buffer_pool_demo,
            actions::algorithm::telemetry_demo,
            actions::algorithm::algorithm_self_test,
            actions::qos::qos_pacer_demo,
            actions::qos::qos_shared_pacer_demo,
            actions::qos::qos_priority_demo,
            actions::qos::qos_adaptive_pacer_demo,
            actions::qos::qos_self_test,
            actions::data::data_compress,
            actions::data::data_coalesce_demo,
            actions::data::data_cache_demo,
            actions::data::data_self_test,
            actions::network::parse_url,
            actions::network::http_get,
            actions::network::http_post,
            actions::network::http_head,
            actions::network::http_request,
            actions::network::client_config,
            actions::network::pool_stats,
            actions::network::clear_cache,
            actions::network::adaptive_window_stats,
            actions::network::metrics_snapshot,
            actions::network::preconnect,
            actions::network::resolve_host,
            actions::network::dialer_demo,
            actions::network::tls_info,
            actions::kcp::kcp_echo_demo,
            actions::transport::socket_demo,
            actions::overview::overview_snapshot,
            actions::acceleration::start_acceleration,
            actions::acceleration::elevate_acceleration,
            actions::acceleration::stop_acceleration,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

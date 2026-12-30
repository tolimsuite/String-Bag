pub mod actions;
mod alloc;
pub mod state;

use std::io;
use std::thread;
use std::time::Duration;

use alloc::TrackingAllocator;
use state::AppState;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{Manager, WindowEvent};

const TRAY_MENU_SHOW: &str = "tray-show";
const TRAY_MENU_QUIT: &str = "tray-quit";
const ACTIVITY_POLL_INTERVAL: Duration = Duration::from_secs(3);
const MAX_ACTIVITY_BATCH: usize = 50;

#[global_allocator]
static GLOBAL: TrackingAllocator = TrackingAllocator;

fn build_autostart_plugin<R: tauri::Runtime>() -> tauri::plugin::TauriPlugin<R> {
    let builder = tauri_plugin_autostart::Builder::new();
    #[cfg(target_os = "macos")]
    let builder = builder.macos_launcher(tauri_plugin_autostart::MacosLauncher::LaunchAgent);
    builder.build()
}

fn show_main_window<R: tauri::Runtime>(app: &tauri::AppHandle<R>) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
}

fn setup_tray(app: &tauri::App) -> tauri::Result<()> {
    let show_item = MenuItem::with_id(app, TRAY_MENU_SHOW, "显示主界面", true, None::<&str>)?;
    let quit_item = MenuItem::with_id(app, TRAY_MENU_QUIT, "退出", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&show_item, &quit_item])?;
    let mut builder = TrayIconBuilder::new()
        .menu(&menu)
        .tooltip("String-Bag")
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| {
            let id: &str = event.id().as_ref();
            match id {
                TRAY_MENU_SHOW => show_main_window(app),
                TRAY_MENU_QUIT => app.exit(0),
                _ => {}
            }
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_main_window(tray.app_handle());
            }
        });
    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }
    builder.build(app)?;
    Ok(())
}

fn spawn_network_activity_bridge<R: tauri::Runtime>(app: tauri::AppHandle<R>) -> io::Result<()> {
    thread::Builder::new()
        .name("endpoint-network-bridge".to_string())
        .spawn(move || {
            let mut last_request_id = 0u64;
            let mut last_dns_id = 0u64;
            loop {
                {
                    let state = app.state::<AppState>();
                    let snapshot = state.activity().snapshot();
                    let requests: Vec<_> = snapshot
                        .recent_requests
                        .into_iter()
                        .filter(|record| record.id > last_request_id)
                        .take(MAX_ACTIVITY_BATCH)
                        .collect();
                    if let Some(last) = requests.last() {
                        last_request_id = last.id;
                    }
                    let dns_queries: Vec<_> = snapshot
                        .recent_dns_queries
                        .into_iter()
                        .filter(|record| record.id > last_dns_id)
                        .take(MAX_ACTIVITY_BATCH)
                        .collect();
                    if let Some(last) = dns_queries.last() {
                        last_dns_id = last.id;
                    }
                    if state.endpoint().is_running()
                        && (!requests.is_empty() || !dns_queries.is_empty())
                    {
                        let mut activities = Vec::with_capacity(requests.len() + dns_queries.len());
                        activities.extend(
                            requests
                                .iter()
                                .map(actions::endpoint::network_activity_from_request),
                        );
                        activities.extend(
                            dns_queries
                                .iter()
                                .map(actions::endpoint::network_activity_from_dns),
                        );
                        state.endpoint().ingest_network_activity(activities);
                    }
                }
                thread::sleep(ACTIVITY_POLL_INTERVAL);
            }
        })
        .map(|_| ())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let _ = std::hint::black_box(embassy_executor::raw::task_from_waker as *const ());
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(build_autostart_plugin())
        .manage(AppState::new())
        .setup(|app| {
            let state = app.state::<AppState>();
            let config = state.endpoint().config();
            if let Err(error) = actions::endpoint::apply_autostart(app.handle(), config.auto_launch)
            {
                eprintln!("autostart update failed: {error}");
            }
            if config.enabled
                && let Err(error) = state.endpoint().start()
            {
                eprintln!("endpoint runtime start failed: {error}");
            }
            setup_tray(app)?;
            if !(config.background_mode && config.silent_start)
                && let Some(window) = app.get_webview_window("main")
            {
                window.show()?;
                window.set_focus()?;
            }
            spawn_network_activity_bridge(app.handle().clone())?;
            Ok(())
        })
        .on_window_event(|window, event| {
            if window.label() != "main" {
                return;
            }
            if let WindowEvent::CloseRequested { api, .. } = event {
                let background_mode = window
                    .app_handle()
                    .state::<AppState>()
                    .endpoint()
                    .config()
                    .background_mode;
                if background_mode {
                    api.prevent_close();
                    let _ = window.hide();
                }
            }
        })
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
            actions::endpoint::endpoint_status,
            actions::endpoint::endpoint_config,
            actions::endpoint::endpoint_save_config,
            actions::endpoint::endpoint_start,
            actions::endpoint::endpoint_stop,
            actions::endpoint::endpoint_sync_now,
            actions::endpoint::endpoint_recent_events,
        ])
        .build(tauri::generate_context!())
        .expect("error while running tauri application");
    app.run(|app_handle, event| match event {
        #[cfg(target_os = "macos")]
        tauri::RunEvent::Reopen {
            has_visible_windows,
            ..
        } => {
            if !has_visible_windows {
                show_main_window(app_handle);
            }
        }
        tauri::RunEvent::Exit => {
            app_handle.state::<AppState>().endpoint().shutdown();
        }
        _ => {}
    });
}

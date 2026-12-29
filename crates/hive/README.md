# hive — String-Bag 网络内核

纯本地网络基础设施库：自研网络算法、缓冲池、指标、TCP socket 调优、系统 TCP 参数快照与回滚、本地测量以及 QoS 调度。不调用任何第三方在线接口，不修改 DNS/路由/网卡等网络环境配置。

## 目录结构

```
hive/src/
├─ lib.rs
├─ error.rs                  # 统一错误类型
├─ algorithm/                # 自研算法
│  ├─ mod.rs
│  ├─ rtt.rs                 # Hive-RTT：时间窗最小基准 + Jacobson/Karles 平滑 + 抖动
│  ├─ bandwidth.rs           # Hive-BW：分桶时间窗最大带宽过滤器
│  ├─ cc.rs                  # HiveCC：延迟 + 投递速率混合的自适应速率控制
│  └─ fair_queue.rs          # DRR：亏空轮转加权公平队列
├─ memory/
│  ├─ mod.rs
│  └─ pool.rs                # BufferPool / PooledBuffer
├─ telemetry/
│  ├─ mod.rs
│  ├─ stats.rs               # LatencySummary、分位数、抖动
│  └─ metrics.rs             # Metrics、Counter、Histogram
├─ transport/
│  ├─ mod.rs
│  └─ socket.rs              # TCP socket 选项应用与探测
├─ platform/
│  ├─ mod.rs                 # 快照、调优方案、应用/回滚、报告
│  ├─ macos.rs               # sysctlbyname (net.inet.tcp.*)
│  ├─ linux.rs               # /proc/sys/net/ipv4/tcp_*
│  └─ windows.rs             # PowerShell Get/Set-NetTCPSetting（Internet 模板）
├─ diagnostics/
│  ├─ mod.rs
│  └─ probe.rs               # TCP 建连探测、回环吞吐基准、默认网关查询
├─ qos/
│  ├─ mod.rs
│  ├─ pacer.rs               # Pacer / SharedPacer 令牌桶
│  ├─ priority.rs            # Priority / PriorityQueue 有界优先级阻塞队列
│  └─ adaptive.rs            # AdaptivePacer：HiveCC + 令牌桶自适应限速
├─ transport/kcp.rs          # 基于 vendor/nest C KCP 的 KcpSession
└─ vendor/                   # vendor/nest(C)、vendor/trochilus(C++)、vendor/queen(Rust) 桥接
```

旧模块路径（`hive::buffer`、`hive::metrics`、`hive::stats`、`hive::socket`、`hive::measure`）保留为兼容别名。

## vendor 桥接（C / C++ / Rust）

`hive/build.rs` 使用 `cc` 编译链接 `vendor/nest`（C11）与 `vendor/trochilus`（C++17）；`Cargo.toml` 通过 path 依赖 `vendor/queen`（Rust）。

| 模块 | 说明 |
|---|---|
| `hive::transport::kcp` | `KcpConfig` / `KcpNoDelay` / `KcpSession`：基于 `vendor/nest` C KCP（ikcp）的安全封装，按「一条报文 = 一个数据报」收发 |
| `hive::vendor::nest` | nest FFI：KCP、msquic 适配（`msquic_toeplitz_hash` / `msquic_self_test`）、netfast 适配（`netfast_hash` / `netfast_self_test`） |
| `hive::vendor::trochilus` | C++ 桥接：brynet 本机 TCP 回环 `loopback_echo` + xtcp 用户态协议栈 `xtcp_self_test` |
| `hive::vendor::queen` | 重导出 `vendor/queen` 的 `congestion`、`kcp`、`quic`、`transport` |
| `hive::vendor::versions()` | 汇总三个 vendor 包及 msquic/netfast/xtcp 实现版本 |

`hive/build.rs` 当前编译：nest 18 个 C 源文件（含 msquic/netfast 适配）；trochilus + xtcp 共 31 个 C++ 源文件（`XTCP_STATIC_BUILD`）。

## 自研算法

| 算法 | 说明 | 主要 API |
|---|---|---|
| **Hive-RTT** | 双桶滚动最小 RTT 基准（路由变化后可自动抬升）+ RFC 6298 风格 SRTT/RTTVAR + 衰减抖动 + RTO 建议值 | `RttEstimator::{sample, srtt, min_rtt, queue_delay, queue_ratio, jitter, rto}` |
| **Hive-BW** | N 桶时间窗最大过滤器：上升快速跟随、下降不瞬间塌缩、旧峰值自动过期 | `BandwidthEstimator::{add_sample, max_bps}` |
| **HiveCC** | 启动（指数探测）→ 稳态（AIMD + 周期探测）→ 探测（提升增益试探，排队过深即中止）；丢包立即乘性回退；输出基础速率、发送增益、建议发送速率与 BDP 在途预算 | `AdaptiveController::{on_sample, rate, pacing_gain, pacing_rate, inflight_budget_bytes, state}`、`AdaptivePacer` |
| **DRR** | 亏空轮转加权公平队列：按 quantum 分配带宽、同流 FIFO、大元素跨轮累积亏空不饥饿 | `DeficitRoundRobin::{add_flow, enqueue, dequeue}` |

## 平台约束

- 系统参数调优支持 **macOS**、**Linux**、**Windows**；其他平台返回不支持，仅 socket 级选项可用。
- 只触碰 TCP 协议栈与 socket 缓冲相关参数，**不碰 DNS、路由、网卡、代理、防火墙/VPN**。
- 修改系统参数通常需要管理员权限；`apply_profile` 返回的 `ApplyReport` 会逐项上报 `Applied / Unchanged / Unsupported / Failed`，并在修改前附带 `TuningSnapshot` 供 `restore` 一键回滚。
- Windows 后端基于 PowerShell `Get-NetTCPSetting` / `Set-NetTCPSetting` 的 `Internet` 模板（需要 Windows 10 / Server 2016+ 及管理员权限）；命令执行抽象为 `CommandRunner`，可在任意平台用模拟执行器测试。

## 使用示例

```rust
use hive::algorithm::{AdaptiveConfig, DeliverySample};
use hive::diagnostics::probe::{ProbeConfig, tcp_probe};
use hive::platform;
use hive::qos::AdaptivePacer;
use std::time::{Duration, Instant};

// 1. 查看当前 TCP 参数
for item in platform::list_tunables() {
    println!("{} = {:?} (supported: {})", item.key, item.value, item.supported);
}

// 2. 应用预置方案并保留回滚快照
if let Some(profile) = platform::profiles().into_iter().find(|p| p.name == "throughput") {
    let report = platform::apply_profile(&profile)?;
    println!("applied={} failed={}", report.applied(), report.failed());
    if let Some(snapshot) = &report.snapshot {
        snapshot.save(std::path::Path::new("hive-snapshot.json"))?;
    }
}

// 3. 回滚到之前保存的快照
let snapshot = platform::TuningSnapshot::load(std::path::Path::new("hive-snapshot.json"))?;
let restored = platform::restore(&snapshot)?;
println!("restored={} failed={}", restored.applied(), restored.failed());

// 4. 本地 TCP 建连探测（目标由调用方指定）
let report = tcp_probe("127.0.0.1:80", &ProbeConfig::default())?;
println!("loss={:.2}% p50={:.2}ms", report.loss_rate * 100.0, report.summary.p50_ms);

// 5. 自适应限速：把投递反馈喂给 HiveCC，令牌桶速率自动跟随
let pacer = AdaptivePacer::new(AdaptiveConfig::new(1_000_000.0))?;
let rate = pacer.on_sample_at(
    DeliverySample::new(200_000, Duration::from_millis(100), Duration::from_millis(10)),
    Instant::now(),
)?;
println!("pacing_rate={rate:.0} B/s");
# Ok::<(), hive::Error>(())
```

## 测试

```bash
cargo test
```

测试只读取本机系统参数、只访问本机回环地址，不会写入系统配置或访问外部网络。

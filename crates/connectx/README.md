# connectx — String-Bag 连接引擎

基于 [`hive`](../hive) 的应用层网络连接优化库：连接复用与预热、Happy Eyeballs 建连、HTTP/1.1 keep-alive 客户端、gzip/deflate 压缩、请求合并（singleflight）、TTL 响应缓存、重定向跟随，以及自研 CX-AWC 自适应并发窗口。

不调用任何第三方在线接口，不修改 DNS 配置（默认每次都走系统原生解析器）。

## 目录结构

```
connectx/src/
├─ lib.rs
├─ error.rs
├─ algo/
│  ├─ mod.rs
│  ├─ adaptive_window.rs     # 自研 CX-AWC 自适应并发窗口 + AdaptiveLimiter（已接入 HTTP 客户端）
│  └─ vendor_cc.rs           # vendor/queen 拥塞控制统一适配（Reno/Cubic/BBR）
├─ net/
│  ├─ mod.rs
│  ├─ resolver.rs            # SystemResolver / 可选 CachedResolver
│  ├─ dialer.rs              # Happy Eyeballs 多地址错峰建连
│  ├─ pool.rs                # ConnectionPool（复用、淘汰、预连接、统计）
│  ├─ tls.rs                 # rustls + 内置根证书（ALPN http/1.1）
│  └─ transport.rs           # Connection：明文/TLS 统一流 + 内置读缓冲
├─ http/
│  ├─ mod.rs
│  ├─ url.rs                 # HttpUrl 解析与重定向地址解析
│  ├─ message.rs             # Method / Request / Response
│  ├─ codec.rs               # 响应头、chunked、限额读取等线协议编解码
│  └─ client.rs              # Client / ClientConfig
├─ data/
│  ├─ mod.rs
│  ├─ cache.rs               # TtlCache
│  ├─ coalesce.rs            # Coalescer（singleflight）
│  └─ compress.rs            # gzip / deflate 压缩解压
└─ vendor.rs                 # vendor 三包桥接与 self_check
```

旧模块路径（`connectx::cache`、`connectx::coalesce`、`connectx::compress`、`connectx::connect`、`connectx::pool`、`connectx::resolver`、`connectx::tls`、`connectx::transport`）保留为兼容别名。`http` 模块保留并拆分为 `url / message / codec / client` 子模块。

## vendor 桥接（C / C++ / Rust）

- `connectx` 直接依赖 `vendor/queen`：`algo::vendor_cc` 将 `queen::congestion` 的 Reno / Cubic / BBR 包装为统一的 `VendorCc`，`algo::vendor_cc::VendorCcKind::{Reno,Cubic,Bbr}` 可选。
- 通过 `hive` 调用 `vendor/nest`（C KCP）与 `vendor/trochilus`（C++ brynet 回环）：`vendor::{KcpSession, nest, trochilus, queen}`。
- `vendor::self_check()` 实际执行三个 vendor 包的功能自检并返回 `VendorSelfCheck` 摘要（nest KCP 回环 + msquic/netfast 自检与哈希、trochilus brynet 回显 + xtcp 握手收发、queen 拥塞控制 + transport 配置 + tquic/quiche 纯 Rust 模块）；`vendor::linked_versions()` 返回版本汇总。
- `tests/vendor_local.rs` 覆盖 nest KCP 多消息内存回环、trochilus C++ 回显、queen 三种拥塞控制算法与整体自检。

## 自研算法：CX-AWC（自适应并发窗口）

面向请求级并发控制，把并发窗口类比 TCP 拥塞窗口，以请求耗时作为 RTT 样本并复用 `hive` 的 Hive-RTT 估计器：

- **SlowStart**：每个 RTT 轮次窗口增加 `floor(window / 2)`（至少 +1），达到上限后转入稳态
- **Steady**：每个 RTT 轮次加性增 `additive_increase`
- **排队膨胀**：`(rtt - min_rtt) / min_rtt > target_queue_ratio` 时窗口乘性回退 `delay_backoff_factor`（至少减 1）并退出慢启动
- **失败反馈**：超时按 `backoff_factor` 回退，其他网络错误按 `error_backoff_factor` 回退，立即进入稳态
- **AdaptiveLimiter**：线程安全地在途请求限制（`acquire` 阻塞等待、`Permit` 释放或窗口扩大时条件变量唤醒）；`Client` 默认启用（`ClientConfig::adaptive_window = Some(AdaptiveWindowConfig::default())`），可通过 `client.window_stats()` 查看窗口、在途数、等待数、RTT 与成败计数；设为 `None` 关闭。

## 优化点（全部在本机代码内完成）

- **连接复用**：keep-alive 连接回池复用，省去重复 TCP/TLS 握手与慢启动
- **预连接**：可提前为热点主机建立连接（`pool().preconnect` / `preconnect_background`）
- **请求合并**：并发的相同 GET 只发出一次请求
- **响应缓存**：按 `Cache-Control: max-age`（或 `ClientConfig::default_cache_ttl`）缓存 GET 响应；`no-store`/`no-cache`/`private` 不缓存；带 `Authorization`/`Cookie` 的请求不缓存不合并
- **压缩**：自动发送 `Accept-Encoding: gzip, deflate` 并解压响应
- **失效连接重试**：幂等方法复用到已被对端关闭的空闲连接时自动换新连接重试一次
- **自适应并发窗口**：按延迟与失败反馈自动调节并发请求数，避免过载排队
- **错误隔离与指标**：`metrics_snapshot()` 提供请求数、缓存/合并命中、连接池命中、收发字节与耗时直方图（含 `adaptive_window`）

## 使用示例

```rust
use std::sync::Arc;
use connectx::{Client, ClientConfig, Request, Scheme};

let client = Client::new();

// 简单 GET（自动复用连接、解压、合并与缓存）
let resp = client.get("http://127.0.0.1:8080/hello")?;
println!("status={} body={}", resp.status, resp.text());

// 自定义请求
let resp = client.send(
    Request::post("http://127.0.0.1:8080/echo", b"payload".to_vec())
        .header("Content-Type", "application/octet-stream"),
)?;

// 预连接热点主机（后台线程）
let client = Arc::new(Client::with_config(ClientConfig::default()));
let task = client.pool().preconnect_background(Scheme::Http, "127.0.0.1".into(), 8080, 4);
task.join().unwrap()?;

// 查看指标与自适应窗口
let metrics = client.metrics_snapshot();
println!("requests={}", metrics.counters["requests"]);
println!("window={:?}", client.window_stats());
# Ok::<(), connectx::Error>(())
```

## 配置要点（`ClientConfig`）

- `pool`: 连接池配置（socket 选项、超时、最大空闲连接数、空闲超时、生命周期、TLS 开关）
- `request_timeout`: 默认请求读写超时（30s）
- `enable_compression`: 是否自动协商并解压（默认开启）
- `coalesce`: 是否合并并发相同 GET（默认开启）
- `max_redirects`: 最大重定向次数（默认 5）
- `cache_capacity` / `default_cache_ttl`: 缓存容量与默认 TTL（默认 256、不缓存）
- `max_body_bytes`: 响应体上限（默认不限制）
- `adaptive_window`: CX-AWC 配置（默认 `Some(AdaptiveWindowConfig::default())`，`None` 关闭）

## 测试

```bash
cargo test
```

- 单元测试在 `src` 各模块内（算法、连接池、解析器、传输、缓存、合并、压缩）
- HTTP 集成测试在 `tests/http_local.rs`（本机回环临时服务）
- HTTPS 集成测试在 `tests/https_local.rs`（测试内即时生成自签证书，验证 TLS 握手/复用/证书校验）

全部测试不访问外部网络。

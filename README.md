# String-Bag

String-Bag 是一个以 **C / C++ / Rust 三语言**构建的本地网络加速项目：Rust 侧提供网络内核 `hive` 与连接引擎 `connectx`，并通过 `vendor/` 下的三个包调用 C 与 C++ 核心能力。

## 目录结构

```
String-Bag/
├─ crates/
│  ├─ hive/                 # Rust 网络内核：自研算法、TCP 调优、测量、QoS、vendor 桥接
│  └─ connectx/             # Rust 连接引擎：连接池、HTTP/1.1、CX-AWC、KCP/vendor 适配
├─ vendor/
│  ├─ nest/                 # C 包：KCP C 核心 + msquic/netfast 库源码
│  │  └─ src/{nest.h,nest.c,kcp/,quic/,stack/}
│  ├─ trochilus/            # C++ 包：brynet + xtcp 库源码 + C ABI 桥接
│  │  └─ src/{trochilus.h,trochilus.cpp,net/,stack/}
│  └─ queen/                # Rust 包：拥塞控制 + KCP 核心 + QUIC 库源码
│     ├─ Cargo.toml
│     └─ src/{lib.rs,congestion/,kcp/,quic/,transport/}
├─ core/                    # Tauri 2 后端（Rust）
├─ src/                     # 前端（Umi Max + Ant Design 6 + GSAP）
│  ├─ modules/overview/     # 概览（实时状态 / 上下行 / 内存 / 服务 / 加速开关与提升幅度）
│  ├─ modules/requests/     # 请求（连接 / DNS 列表、概览仪表盘、连接与 DNS 详情）
│  ├─ modules/config/       # 配置（调优方案、系统参数、快照与应用/回滚报告）
│  ├─ modules/traffic/      # 流量统计（实时趋势、主机排行、分流占比、连接池与自适应窗口）
│  ├─ modules/tools/        # 工具（诊断、内核自检、HTTP 调试、算法 / QoS / 数据 / 传输）
│  ├─ layouts/              # 布局（basic-layout / menu / style / 页面切换动效）
│  ├─ components/           # 公共组件库（SurfaceCard / PageHeader / PillTabs / StatTile / KeyValuePanel / AnimatedNumber / Reveal / PageTransition / ContextMenu / Sparkline 等）
│  ├─ hooks/                # 公共 hooks（use-traffic-meter）
│  ├─ constant/             # 全局常量与枚举
│  ├─ locales/              # 全局中英文文案 + 合并各模块局部文案
│  ├─ styles/               # 全局样式
│  ├─ utils/                # 公共工具（格式化 / 流量序列 / 剪贴板 / 错误）
│  ├─ requests.ts           # Tauri 命令调用封装
│  ├─ system-config.ts      # 系统品牌配置
│  ├─ app.tsx               # 运行时配置（antd 主题、错误边界）
│  ├─ loading.tsx           # 路由加载组件
│  └─ typings.d.ts
├─ config/{config.ts,routes.tsx}  # Umi 配置与路由
└─ package.json / tsconfig.json / bun.lock
```

## 三语言核心与调用关系

| 包 | 语言 | 已编译接入 | 说明 |
|---|---|---|---|
| `vendor/nest` | C11 | KCP（`ikcp`）、msquic 适配（Toeplitz、滑动窗口极值、Range 系列）、netfast 适配（hash/list/rb_tree/trie/queue/log/ip_metrics） | 供 `hive::transport::KcpSession`、`hive::vendor::nest` 调用；其余 msquic/netfast 源码保留在 `src/quic`、`src/stack` |
| `vendor/trochilus` | C++17 | brynet 回环回显 + xtcp 全部源文件（30 个 `.cpp`，真实握手/收发自检） | 供 `hive::vendor::trochilus` 调用 |
| `vendor/queen` | Rust | `congestion`、`kcp`、`kcp_io`、`kcp2_std`、`kcp2_embassy`、tquic/quiche 纯 Rust 模块（ranges/window/timer_queue、minmax/buffers/flowcontrol/rand） | 供 `hive`、`connectx` 直接依赖；其余 tquic/quiche 完整栈源码保留在 `src/quic` |

`core/`（Tauri 后端）通过 `actions/` 下的 12 个模块（system、overview、acceleration、vendor、tuning、diagnostics、algorithm、qos、data、network、kcp、transport）暴露 62 个 Tauri 命令，覆盖 `hive` 与 `connectx` 的全部功能，并调用三个 vendor 包的自检。`overview_snapshot` 汇总本应用进程内存、系统网络计数器、本地 IP、运行时长以及最近的 HTTP / DNS 活动。`start_acceleration` 先采集调优快照再应用默认调优方案并启动优化线程：加速期间每 2 秒循环执行 vendor 自检、diagnostics 回环探测/吞吐、algorithm（RTT/带宽/自适应控制）、qos、data（gzip 压缩往返）、network、kcp、transport 自检与演示，并根据延迟压力在 `throughput` 与 `low_latency` 调优方案之间自动切换；若系统调优需要管理员授权但未完成，会话仍以 `pending_authorization` 保持运行（用户态引擎加速立即生效），`elevate_acceleration` 可在不停止会话的情况下重新发起授权并补齐系统参数；`stop_acceleration` 停止线程并按快照回滚。macOS 非 root 时，加速开关与配置页的应用/回滚都会先校验参数，再把写入合并成一次 `sysctl -w`，优先通过 `Security.framework` 的 `AuthorizationExecuteWithPrivileges` 弹出系统管理员授权框，失败时回退到 `osascript` 的 `with administrator privileges`，写入后带重试校验实际值；取消授权会返回明确提示，后台自动切换方案不会弹授权框，而是跳过并记录 `last_error`。

- `hive` 通过 `build.rs`（`cc` crate）编译链接 `vendor/nest`（C）与 `vendor/trochilus`（C++），并依赖 `vendor/queen`（Rust）；对外提供 `hive::vendor::{nest,trochilus,queen}` 与 `hive::transport::kcp`。
- `connectx` 直接依赖 `vendor/queen`（`algo::vendor_cc` 统一封装 Reno/Cubic/BBR），并通过 `hive` 调用 `vendor/nest`（KCP）与 `vendor/trochilus`（C++ 回环）；`connectx::vendor::self_check()` 对三个 vendor 包做实际功能自检。

## 构建与测试

```bash
cd crates/hive && cargo test          # 98 tests
cd crates/connectx && cargo test      # 55 unit + 22 http + 2 https + 5 vendor tests
cd vendor/queen && cargo test         # 184 tests
cd core && cargo test                 # 51 tests
```

前端（Umi Max + Ant Design 6 + Bun）：

```bash
bun install                 # 安装依赖并执行 max setup
bun run dev                 # 启动 Umi 开发服务器（http://localhost:1420）
bun run typecheck           # TypeScript 类型检查
bun run build               # 构建前端到 dist/
```

Tauri 桌面端：

```bash
bun tauri:dev              # 等价于 bun run tauri dev
bun tauri:build            # 等价于 bun run tauri build
```

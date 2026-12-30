# String-Bag

String-Bag 是一个以 **C / C++ / Rust 三语言**构建的跨平台（Windows / macOS / Linux）桌面终端：既提供本地网络加速（Rust 网络内核 `hive` 与连接引擎 `connectx`，并通过 `vendor/` 下的三个包调用 C 与 C++ 核心能力），也内置后台静默运行的终端安全管理与防泄密 Agent（`crates/endpoint`），可与自建 **Insight** 后端绑定，用于直播间或员工电脑的统一管理。

终端安全能力对应：

- 终端状态一目了然：设备编号自动登记、在线心跳、绑定员工或直播间、权限与最近事件集中展示。
- 关键过程可查询：应用/窗口活动、进程快照、工作沟通应用记录、上网行为（浏览器窗口与连接引擎 HTTP/DNS 活动）。
- 降低数据泄露风险 / 文件防泄密：剪贴板敏感内容检测与可选阻断、敏感文件变动监控、可移动存储写入告警。
- 上网行为与按域名阻断：记录浏览器窗口及连接引擎 HTTP/DNS 请求；**无需浏览器扩展**，直接只读解析本地浏览器历史数据库（Chrome / Edge / Brave / Chromium / Vivaldi / Opera / Arc / QQ/360/搜狗等 Chromium 系、Firefox / Zen / Waterfox / LibreWolf / Floorp、macOS Safari），首次运行全量导入历史访问记录，之后增量同步（网址、标题、域名、访问时间、停留时长、访问方式）；同时被动采集本机已建立的 TCP 联网连接并关联进程（macOS `lsof`、Linux `ss` / `/proc/net/tcp`、Windows `netstat -ano`），可查看其他软件连接了哪些远程地址。按阻断域名/允许域名策略在连接引擎、DNS 解析、预连接、拨号与诊断目标上执行阻断并上报事件；浏览器窗口命中阻断域名时记录告警事件（不修改系统 DNS/hosts/路由/代理配置）。
- 屏幕录像：按策略或远程指令采集录像帧，并在 Insight 中按时间线回放（实时屏幕监控已按需求移除）。
- 远程协助：Insight 管理端可下发消息通知、开始/停止录像等指令，并查看指令执行结果。
- 安静驻留：默认静默启动到系统托盘、关闭窗口最小化到托盘、支持开机自启，界面精简为概览、终端监控、安全防护、设置四个页面；网络加速保留在概览页并可继续通过隐藏的原有高级页面访问。

## 目录结构

```
String-Bag/
├─ crates/
│  ├─ hive/                 # Rust 网络内核：自研算法、TCP 调优、测量、QoS、vendor 桥接
│  ├─ connectx/             # Rust 连接引擎：连接池、HTTP/1.1、CX-AWC、KCP/vendor 适配
│  └─ endpoint/             # 终端安全 Agent：采集、DLP、离线队列、屏幕快照/录像帧、Insight 同步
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
│  ├─ modules/device-overview/ # 概览（终端身份 / 绑定 / 实时状态 / 防护统计 / 加速开关）
│  ├─ modules/monitor/      # 终端监控（录像状态、应用与沟通、进程、上网行为）
│  ├─ modules/security/     # 安全防护（DLP 告警与本地策略）
│  ├─ modules/settings/     # 设置（Insight 接入、后台静默/自启、采集策略）
│  ├─ modules/device/       # 终端共享类型、命令封装、轮询 hooks、文案
│  ├─ modules/overview/     # 旧版网络加速概览（隐藏路由，仍可访问）
│  ├─ modules/requests/     # 请求（隐藏路由）
│  ├─ modules/config/       # 配置（隐藏路由）
│  ├─ modules/traffic/      # 流量统计（隐藏路由）
│  ├─ modules/tools/        # 工具（隐藏路由）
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

`core/`（Tauri 后端）通过 `actions/` 下的 13 个模块（system、overview、acceleration、vendor、tuning、diagnostics、algorithm、qos、data、network、kcp、transport、endpoint）暴露 Tauri 命令，覆盖 `hive` 与 `connectx` 的全部功能，并调用三个 vendor 包的自检。`endpoint` 模块提供 `endpoint_status`、`endpoint_config`、`endpoint_save_config`、`endpoint_start`、`endpoint_stop`、`endpoint_sync_now`、`endpoint_recent_events` 命令，台账与采集策略来自 Insight；所有 HTTP/DNS/预连接/拨号/诊断出站命令都会先按域名阻断策略校验；后台线程会把连接引擎新产生的 HTTP/DNS 活动转发给终端 Agent 作为上网行为事件。`overview_snapshot` 汇总本应用进程内存、系统网络计数器、本地 IP、运行时长以及最近的 HTTP / DNS 活动。`start_acceleration` 先采集调优快照再应用默认调优方案并启动优化线程：加速期间每 2 秒循环执行 vendor 自检、diagnostics 回环探测/吞吐、algorithm（RTT/带宽/自适应控制）、qos、data（gzip 压缩往返）、network、kcp、transport 自检与演示，并根据延迟压力在 `throughput` 与 `low_latency` 调优方案之间自动切换；若系统调优需要管理员授权但未完成，会话仍以 `pending_authorization` 保持运行（用户态引擎加速立即生效），`elevate_acceleration` 可在不停止会话的情况下重新发起授权并补齐系统参数；`stop_acceleration` 停止线程并按快照回滚。macOS 非 root 时，加速开关与配置页的应用/回滚都会先校验参数，再把写入合并成一次 `sysctl -w`，优先通过 `Security.framework` 的 `AuthorizationExecuteWithPrivileges` 弹出系统管理员授权框，失败时回退到 `osascript` 的 `with administrator privileges`，写入后带重试校验实际值；取消授权会返回明确提示，后台自动切换方案不会弹授权框，而是跳过并记录 `last_error`。

- `hive` 通过 `build.rs`（`cc` crate）编译链接 `vendor/nest`（C）与 `vendor/trochilus`（C++），并依赖 `vendor/queen`（Rust）；对外提供 `hive::vendor::{nest,trochilus,queen}` 与 `hive::transport::kcp`。
- `connectx` 直接依赖 `vendor/queen`（`algo::vendor_cc` 统一封装 Reno/Cubic/BBR），并通过 `hive` 调用 `vendor/nest`（KCP）与 `vendor/trochilus`（C++ 回环）；`connectx::vendor::self_check()` 对三个 vendor 包做实际功能自检。

## 与 Insight 联动

1. 在 Insight 后端配置接入令牌并启动（默认 API 地址 `http://127.0.0.1:8080/apis/insight.tolim.cn/v1`）：

   ```bash
   export INSIGHT_ENDPOINT__ENROLLMENT_TOKEN='至少24位随机字符串'
   # 可选：INSIGHT_ENDPOINT__MAX_SCREENSHOT_BYTES / INSIGHT_ENDPOINT__OFFLINE_AFTER_SECS
   ```

2. 在本应用「设置」页填写服务器地址与接入令牌并保存，终端会自动注册并获得设备编号（如 `SB-AB12CD`）。
3. 在 Insight 管理端的「终端管理」与「员工管理」中把设备绑定到指定员工或某个直播间（一对一绑定），并可调整采集/防泄密策略、查看屏幕快照与录像回放、查询活动/沟通/进程/上网行为、处理 DLP 告警，以及下发抓屏、消息、开始/停止录像等远程协助指令。
4. Agent 在断网时会将事件与录像帧暂存到本地离线队列（默认 50 MiB 上限），恢复连接后自动补传；设备令牌仅以 SHA-256 哈希保存在 Insight 中。Insight 的「员工管理」与绑定员工候选列表直接读取 BrainID 用户目录。
5. 浏览器历史读取权限：macOS Safari 历史库受系统隐私保护，需要在「系统设置 → 隐私与安全性 → 完全磁盘访问权限」中为 String-Bag 授权；未授权时概览页「浏览器历史权限」会显示 `missing` 并产生提示事件。无痕/隐私窗口不会写入浏览器历史库，因此不会被历史采集覆盖；系统联网连接事件记录远程 IP:端口与进程名，不抓取数据包内容。

## 构建与测试

```bash
bash scripts/verify-all.sh             # hive / connectx / endpoint / queen / core 全量检查
cd crates/endpoint && cargo test       # 68 tests
cd crates/hive && cargo test           # 98 tests
cd crates/connectx && cargo test       # 55 unit + 22 http + 2 https + 5 vendor tests
cd vendor/queen && cargo test          # 184 tests
cd core && cargo test                  # 82 tests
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

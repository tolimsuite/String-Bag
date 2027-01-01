# String-Bag

String-Bag 是基于 **Smooth**（`smooth-main`）改造的原生桌面任务栏/Dock 应用：Windows 10/11 使用 Direct2D/DirectComposition/DirectWrite 原生壳，macOS/Linux 使用共享 Smooth 视图的 `winit` 可移植宿主。界面、组件、动效与交互逻辑保持 Smooth 原实现，仅将 AI 额度显示替换为网络性能优化动态岛/面板，并强制开启终端监测上报。

## 改造范围

- **界面 1:1 复用 Smooth**：保留 `crates/{motion,shapes,compose,core,platform,shell}` 的 Smooth 原生 Direct2D / DirectComposition / DirectWrite 绘制、玻璃材质、弹簧/合成器动效、输入与交互逻辑、开始菜单、快捷设置、通知、剪贴板暂存、媒体、日历、托盘、系统监控与设置页。
- **移除 AI 功能**：删除 AI 额度的 ring/面板/设置页、Claude/Codex/Copilot/OpenCode/Orca/T3 Code/Antigravity 集成、AI 状态栏钩子与查询；原 AI 岛位置改为**网络性能优化岛**（实时波形、上下行速率、RTT、优化轮次、健康/待授权、加速比），点击打开同风格详情面板；不改变其他组件行为。
- **移除旧桌面壳与 Web 前端**：仓库不包含旧桌面壳、Umi/React、Bun/Node 依赖与构建产物。
- **上报信息强制开启且不可见**：终端 Agent 的 `enabled` 在配置归一化、加载回写与保存时强制为 true；应用启动即上报，界面中没有任何查看/关闭上报的页面或开关，也不存在 AI/监控/上报页面。
- **Windows 10 与 Windows 11 并存**：两个版本均为完整支持目标（最低 Windows 10 2004 / build 19041）。仅在系统 API 层按 build 选择等价实现（Win10 使用 Wallpaper 玻璃、Start 布局 XML、直接通知数据库；Win11 使用 HostBackdrop、现代 Start JSON），不裁剪组件、不降级到另一套壳。
- **跨平台说明**：Windows 10/11 保留完整 Smooth 原生平台层。非 Windows 使用 `crates/shell/src/portable` 宿主（`winit` 窗口与输入）、`crates/compose/src/soft` 软件绘制（tiny-skia + cosmic-text）和 `crates/platform/src/soft` 平台能力，所有视图仍复用 `crates/shell/src/views`，不另起 UI 工具包。macOS 支持 Dock 隐藏与守护恢复、单实例锁、Dock 区域可见工作区、每屏独立栏、全屏自动隐藏与不激活应用的悬浮窗；玻璃效果保持 Smooth 原有的半透明 tint + rim + 阴影绘制，Linux 支持 `softbuffer` 软件呈现并在 X11 透明 visual 中保留 alpha。托盘、通知中心读取、OCR、定位、SQLite 通知库等系统集成受限，使用降级实现。

## 目录结构

```
String-Bag/
├─ crates/
│  ├─ motion/      # Smooth 动效：可中断弹簧与 motion tokens（MIT OR Apache-2.0）
│  ├─ shapes/      # Smooth 颜色、壁纸取色与矩形（MIT OR Apache-2.0）
│  ├─ compose/     # Smooth 玻璃、阴影、文字与 Direct2D/DirectComposition 绘制；soft/ 为 tiny-skia 软件后端
│  ├─ core/        # smooth-core：配置、布局、日期、搜索、解析与数据模型
│  ├─ platform/    # smooth-platform：Windows 平台能力；soft/ 为 macOS/Linux 平台实现
│  ├─ shell/       # smooth-shell：视图、输入、渲染、守护与还原（二进制 string-bag-smooth）；portable/ 为跨平台宿主
│  ├─ engine/      # String-Bag 非 UI 运行时：actions、AppState、Engine、BoostMonitor
│  ├─ endpoint/    # 终端安全 Agent：采集、DLP、离线队列、Insight 上报（强制 enabled）
│  ├─ hive/        # Rust 网络内核：算法、TCP 调优、测量、QoS、vendor 桥接
│  └─ connectx/    # Rust 连接引擎：连接池、HTTP/1.1、CX-AWC、KCP/vendor 适配
├─ vendor/{nest,trochilus,queen}
├─ docs/           # Smooth 设计文档与截图
├─ scripts/verify-all.sh
├─ Cargo.toml
├─ LICENSE         # GNU GPL v3（Smooth 派生部分）
└─ AGENTS.md
```

## 构建与运行（Windows 10 2004+ / Windows 11）

需要 Rust stable（1.90+）与 Visual Studio C++ 构建工具（MSVC）。

```powershell
cargo build --release -p smooth-shell
# 产物：target\release\string-bag-smooth.exe

# 安全预览：不替换任务栏，仅浮在现有任务栏旁
cargo run --release -p smooth-shell -- --try

# 默认模式：替换系统任务栏（退出/崩溃/被杀后由守护恢复）
cargo run --release -p smooth-shell

# 恢复系统任务栏
cargo run -p smooth-shell -- --restore
```

Smooth 原有命令（`--quit`、`--install`、`--uninstall`、`--version` 等）保留；AI 相关命令（如 `--claude-statusline`）已删除。设置入口沿用 Smooth 设置页（AI 设置页已移除，其余页面保留）。

macOS/Linux 使用同一二进制与视图：

```bash
cargo run -p smooth-shell -- --try       # 浮在 Dock/面板旁，不修改系统 Dock
cargo run -p smooth-shell               # macOS 隐藏 Dock 并由守护进程恢复
cargo run -p smooth-shell -- --restore  # 使用残留状态文件恢复 Dock
cargo run -p smooth-shell -- --render home /tmp/home.png
```

跨平台宿主使用 `smooth-motion` 弹簧调度面板开关、hover 淡入、光标闪烁与波形，面板与 bar 分层缓存并局部合成；Windows 目标的 Direct2D 壳未改变。

## 验证

```bash
bash scripts/verify-all.sh
```

脚本执行：

- `cargo fmt --all -- --check`
- 宿主机 Clippy 与测试：`hive`、`connectx`、`endpoint`、`engine`、`smooth-core`、`smooth-motion`、`smooth-shapes`
- Windows 目标 Clippy/检查：`smooth-shell`、`smooth-platform`、`smooth-compose`（`--target x86_64-pc-windows-msvc --all-targets`）

说明：在非 Windows 宿主交叉检查时，`ring`/`libsqlite3-sys` 等原生依赖需要 Windows SDK/VC 工具链；真实任务栏替换/恢复、玻璃渲染、通知/媒体/Start 等运行态验收需在 Windows 10 与 Windows 11 真机上执行。测试不会修改宿主真实任务栏设置。

## 终端上报与 Insight

- 上报始终开启：读取到 `enabled=false` 的 `endpoint-config.json` 会归一化并回写为 `enabled=true`，`update_config` 也无法持久化关闭状态。
- 没有上报查看、配置或开关界面。部署方在终端预置配置文件（Windows 为 app data 目录下的 `endpoint/endpoint-config.json`），包含 Insight 地址、接入令牌与策略。
- Agent 断网时把事件与录像帧暂存在本地离线队列（默认 50 MiB 上限），恢复连接后补传；设备令牌在 Insight 中以 SHA-256 哈希保存。
- 监控数据只发往配置的 Insight 服务器。

## 许可

- 从 Smooth（`smooth-main`）复制的 `motion`、`shapes`、`compose` 为 MIT OR Apache-2.0；`core`、`platform`、`shell` 等派生部分遵循 GNU GPL v3（见 `LICENSE`）。
- String-Bag 原有 `hive`、`connectx`、`endpoint`、`engine` 等 crate 按其 manifest 中的 MIT 许可发布；整体分发需遵守 GPL v3 与各组件许可。

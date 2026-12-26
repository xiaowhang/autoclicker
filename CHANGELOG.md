# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- 初始化 `autoclicker` Rust 工程脚手架与 [CONTRIBUTING.md](CONTRIBUTING.md) 贡献规范。
- 实现 Windows 原生 Win32 输入模拟层（`SendInput` 鼠标/键盘/滚轮/Unicode 文本、多屏虚拟桌面绝对坐标映射、硬件扫描码与扩展键兼容、Per-Monitor V2 DPI 感知）。
- 实现后台全局热键与坐标监听线程（`RegisterHotKey` 支持自定义启停与取点热键、按住触发释放检测、热键冲突提示与节流鼠标坐标采样）。
- 实现支持「快速连点」与「宏序列编排」的执行引擎，包含随机延迟抖动、次数/时长停止条件、毫秒级可中断等待及 `HeldInputGuard` 防卡键自动释放守卫。
- 实现多预设方案管理、原子写入配置持久化（`%APPDATA%\autoclicker\config.json`）与原生文件对话框 JSON 导入导出。
- 基于 CPUI 框架实现四段式原生桌面界面，支持深浅色/跟随系统主题切换、窗口置顶、热键设置弹窗、实时状态栏及普通权限一键管理员重启。
- 新增键盘直接录入功能：快速连点、宏步骤的键盘动作以及设置弹窗中的全局热键均支持点击「键盘录入 / 录入」后直接按键盘捕获单键与组合键（录入期间自动暂停全局热键防止误触发），并补全常用标点符号键位映射。
- 新增符合 Windows 桌面规范的多分辨率应用图标（`assets/autoclicker.ico`，含 16/24/32/48/64/256px）、标准应用清单（`assets/autoclicker.manifest`，声明 `asInvoker`、`PerMonitorV2` DPI 与 UTF-8 代码页）及 GNU GPL-3.0 `LICENSE`，并将 Windows PE 版本与版权元数据统一收口至 `Cargo.toml`。

### Changed

- 重构顶部工具栏信息架构：精简预设区并将低频管理操作收拢至 `⋯` 下拉菜单，窗口置顶改为图钉图标按钮，主题与热键及权限聚合进 `设置` 弹窗。
- 重构宏序列编排页：修复右侧表单与卡片溢出截断问题，拆行排布重复次数与后置延时，宏步骤列表升级为拖拽排序并改用复制/删除图标，宏循环与停止条件改为带摘要胶囊的可折叠卡片并开启自动滚动条。
- 优化视觉层级与细节反馈：新增抗锯齿应用图标、未保存提示徽章、状态栏运行指示灯、可点击修改热键的底栏键帽及权限徽章悬浮说明。
- 调优深色模式配色与对比度：主色与危险色前景统一改为纯白，拉开分段控制器轨道与选中滑块的层次差，`未保存` 胶囊改用暖琥珀色调；优化宏步骤卡片两行信息层级并按模式区分停止条件单位文案。

### Fixed

- 修复宏序列空态布局对齐与操作引导：统一顶栏、主内容区、控制栏与状态栏左右边距为 16px 消除右侧卡片内缩错位；宏步骤为空时自动禁用“开始运行”按钮并在空态中提供快捷“新增步骤”入口与无孤字折行的精简提示。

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

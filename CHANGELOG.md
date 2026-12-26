# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [1.0.0] - 2026-12-26

### Added

- **双模式自动点击与宏引擎**：支持「快速连点」（单动作循环与快捷节拍预设）与「宏序列编排」（多步骤拖拽排序、单步启停、单步重复、后置延时与可折叠循环面板）。
- **Windows 原生输入模拟层**：基于 Win32 `SendInput` 实现鼠标按键/双击/按住/滚轮/移动、键盘单键/组合键/按下抬起（同时附带虚拟键码与硬件扫描码、扩展键标记）以及 Unicode 文本输入，支持多显示器虚拟桌面负坐标与 Per-Monitor V2 DPI 感知。
- **全局热键与直接键盘录入**：后台消息线程注册全局 `F6` 启停与 `F8` 取点热键，支持「热键切换」与「按住运行」模式及热键冲突提示；动作面板与热键设置均支持一键点击后直接按键盘录入单键/组合键（含标点键位与自冲突修饰键校验）。
- **防卡键与毫秒级急停保护**：基于 `Condvar` 实现长延时毫秒级中断，配合 `HeldInputGuard` RAII 守卫在任何停止路径自动逆序释放全部未抬起键位。
- **多预设管理与桌面体验**：支持多预设新建、重命名、删除与 JSON 导入导出，退出自动原子保存至 `%APPDATA%\autoclicker\config.json`；提供浅色/深色/跟随系统主题（针对深色模式对比度深度调优）、窗口图钉置顶、实时状态栏与普通权限一键管理员提权重启。
- **原生 Windows 分发规范**：内嵌多分辨率 `autoclicker.ico`（16–256px）、应用清单（`asInvoker` / `PerMonitorV2` / UTF-8）、简体中文 PE 版本元数据与 GNU GPL-3.0 强制开源协议，并接入 GitHub Actions CI 与自动 Release 发布流程。

[Unreleased]: https://github.com/xiaowhang/autoclicker/compare/v1.0.0...HEAD
[1.0.0]: https://github.com/xiaowhang/autoclicker/releases/tag/v1.0.0

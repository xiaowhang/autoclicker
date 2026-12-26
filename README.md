# AutoClicker

基于 Rust **CPUI** 纯 CPU 渲染原生桌面框架与 Windows 原生 **Win32 API** 开发的轻量级鼠标键盘连点与宏工具。无需 GPU 上下文、无需 WebView/Electron 运行时，单文件约 4.5 MB，空闲内存占用极低。

[![License: GPL-3.0](https://img.shields.io/badge/License-GPL--3.0--or--later-blue.svg)](LICENSE)
[![Platform: Windows](https://img.shields.io/badge/Platform-Windows%2010%2F11-0078D4.svg)](https://github.com/xiaowhang/autoclicker/releases)
[![Rust: 1.89+](https://img.shields.io/badge/Rust-1.89%2B-orange.svg)](https://www.rust-lang.org/)

---

## 核心特性

- **双运行模式**
  - **快速连点**：针对单个鼠标按键、滚轮、键盘单键/组合键或文本输入进行高速循环，支持快捷间隔预设与随机抖动（`±ms`）。
  - **宏序列编排**：支持多步骤动作自由组合、拖拽排序（`Alt+↑/↓` 键盘排序）、单步启用/禁用、单步重复次数、后置延时、轮次间隔与可折叠循环面板。
- **完整鼠标与键盘动作**
  - **鼠标**：左/右/中键单击、双击、按下、抬起、滚轮上下滚动、移动；支持「跟随当前鼠标」与「固定屏幕坐标」（按全局热键 `F8` 一键捕获多屏物理像素坐标）。
  - **键盘**：单键、组合键（`Ctrl / Shift / Alt / Win` 自动防自冲突校验）、按下/抬起、Unicode 中英文文本输入；支持**点击「键盘录入」直接按键捕获**，底层同时发送虚拟键码与硬件扫描码（含扩展键标记），兼顾办公软件与游戏。
- **全局热键与防卡键安全机制**
  - 支持自定义全局启停热键（默认 `F6`）与屏幕取点热键（默认 `F8`），支持「热键切换」与「按住运行」两种触发模式。
  - 支持手动停止、指定次数/轮次上限与定时秒数上限；长延时等待可毫秒级立即打断。
  - 内置 `HeldInputGuard` 防卡键守卫：无论手动急停、达到上限还是关闭窗口，均自动逆序释放所有尚未抬起的鼠标与键盘键位。
- **多预设管理与原生桌面体验**
  - 支持多套预设方案新建、重命名、切换、删除与 JSON 导入/导出；退出时自动原子保存配置至 `%APPDATA%\autoclicker\config.json`。
  - 支持浅色 / 深色 / 跟随系统主题切换、窗口图钉置顶、实时状态栏（运行指示灯、计数、耗时、鼠标坐标），默认普通权限启动并在状态栏与设置中提供一键「管理员重启」以兼容高权限窗口与全屏游戏。

---

## 下载与使用

前往 [Releases](https://github.com/xiaowhang/autoclicker/releases) 下载最新版本的 `autoclicker-windows-x86_64.exe`（或压缩包），解压后直接双击运行，无需安装。

### 默认快捷键

| 快捷键 | 作用 | 说明 |
| :--- | :--- | :--- |
| `F6` | 开始 / 停止运行 | 支持在底部切换为「按住运行」模式 |
| `F8` | 全局捕获屏幕坐标 | 当动作设为固定坐标或鼠标移动时，自动填入当前鼠标坐标 |

> 点击顶部 `设置` 按钮或底部热键键帽，即可通过下拉选择或直接按键盘自定义热键。若在部分高权限程序或全屏游戏中点击无效，点击右下角「管理员重启」即可提权运行。

---

## 本地构建与测试

环境要求：Windows 10/11、Rust `1.89+`（MSVC 工具链）与 Windows SDK。

```powershell
# 运行质量门禁（格式、静态检查、单元测试）
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test

# 构建 Release 单文件可执行程序
cargo build --release
```

构建产物位于 `target\release\autoclicker.exe`（已通过 `build.rs` 自动嵌入多分辨率图标、应用清单与中文版本元数据）。

---

## 项目结构

```text
autoclicker/
├── assets/
│   ├── autoclicker.ico        # 多分辨率 Windows 图标（16–256px）
│   └── autoclicker.manifest   # Windows 应用清单（asInvoker / PerMonitorV2 / UTF-8）
├── build.rs                   # Win32 PE 图标、清单与版本元数据嵌入脚本
├── src/
│   ├── main.rs                # 入口与 CPUI 窗口初始化
│   ├── model/                 # 虚拟键码、动作模型、预设与运行态定义
│   ├── win32/                 # SendInput、全局热键、DPI 感知与 UAC 提权
│   ├── engine/                # 可中断执行引擎与 HeldInputGuard 防卡键守卫
│   ├── storage/               # 原子配置持久化与 JSON 预设导入导出
│   └── ui/                    # CPUI 界面组件、深浅色主题与离屏快照验收用例
├── CHANGELOG.md
├── CONTRIBUTING.md
└── LICENSE
```

---

## 工程规范与变更日志

- 贡献流程、提交规范（Conventional Commits 1.0.0）与版本规范请查阅 [CONTRIBUTING.md](CONTRIBUTING.md)。
- 版本变更历史请查阅 [CHANGELOG.md](CHANGELOG.md)。

## 开源协议

本项目采用 [GNU General Public License v3.0 (GPL-3.0-or-later)](LICENSE) 强制开源协议，任何基于本项目的修改或衍生分发均须以相同协议开放源代码。

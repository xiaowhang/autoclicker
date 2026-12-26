# 贡献与工程规范指南

本项目严格遵循以下三项业界标准，并结合 Rust 桌面端工程实践补充了提交粒度、白名单与安全红线约束：

- **提交规范**：[Conventional Commits 1.0.0](https://www.conventionalcommits.org/en/v1.0.0/)
- **语义化版本**：[Semantic Versioning 2.0.0](https://semver.org/spec/v2.0.0.html)
- **变更日志格式**：[Keep a Changelog 1.1.0](https://keepachangelog.com/en/1.1.0/)

---

## 1. 提交信息规范（Conventional Commits 1.0.0）

### 1.1 原子化与提交粒度（最核心）

- **单一职责（Atomic Commit）**：一次提交只解决一个独立问题。严禁把「顺手格式化代码」「顺手重构」和「修复 Bug」混在同一个 commit 中，确保 `git blame` 清晰且 `git revert` 不误伤无关代码。
- **提交态可构建**：合入主分支的每一个 commit 都必须能通过编译、Lint 与基础测试（`cargo fmt --check`、`cargo clippy`、`cargo test` 全绿），保证 `git bisect` 二分定位回归时不会卡在损坏的中间提交。

### 1.2 锁定的 `type` 与 `scope` 白名单

标准格式：

```text
<type>[optional (<scope>)][!]: <中文描述>

[optional body]

[optional footer(s)]
```

#### 允许的 `type`（沿用 Angular 集合，禁止自造）

| Type | 职责边界 | 对应版本变更 |
|---|---|---|
| `feat` | 新增业务功能或用户可见能力 | `MINOR` |
| `fix` | 修复缺陷 | `PATCH` |
| `refactor` | 既非新增功能也非修 Bug 的代码重构 | 无 |
| `perf` | 性能优化 | `PATCH` |
| `test` | 新增或修正单元测试 / 集成测试 | 无 |
| `docs` | 仅文档变更（README、架构文档、CHANGELOG、CONTRIBUTING 等） | 无 |
| `build` | 构建系统或依赖变更（`Cargo.toml`、`Cargo.lock`） | 无 |
| `ci` | CI/CD 或 Git 钩子配置变更（`.github/`、`lefthook.yml`） | 无 |
| `style` | 不影响代码逻辑的纯格式调整 | 无 |
| `chore` | 工程脚手架、配置维护等杂项任务 | 无 |
| `revert` | 回滚历史提交 | 视情况 |

#### 锁定的 `scope` 白名单（禁止编造同义词）

`scope` 必须取自以下仓库模块/子系统枚举；**跨多模块改动直接省略 `scope`**：

| Scope | 归属范围 |
|---|---|
| `model` | `src/model/` 数据模型、虚拟键码表与运行态消息 |
| `win32` | `src/win32/` Win32 原生输入模拟、全局热键、窗口置顶与提权 |
| `engine` | `src/engine/` 自动点击执行引擎与防卡键守卫 |
| `storage` | `src/storage/` 配置持久化、多预设方案与 JSON 导入导出 |
| `ui` | `src/ui/` CPUI 桌面界面与交互组件 |
| `infra` | 根工程配置、`Cargo.toml`、构建配置与脚本 |
| `docs` | `docs/`、`README.md`、`CHANGELOG.md`、`CONTRIBUTING.md` |
| `ci` | `.github/workflows/`、`lefthook.yml` |

### 1.3 标题（Subject）写作风格

- **统一语种**：统一采用 **英文 `type[(scope)][!]` + 中文描述**，禁止中英文风格随意混用。
- **长度与标点**：整行标题控制在 **72 字符以内**，末尾**不加句号**（`.` / `。`）。
- **禁止阶段与计划编号**：标题中不得出现 `Phase 0`、`Step 1`、`P1`、`M0`、`Week 1`、`第1阶段` 等计划/里程碑编号。
- **禁止空洞动词与过程痕迹**：
  - 禁止：`更新文件`、`修复 bug`、`优化代码`、`微调`、`update files`、`fix bug`、`minor changes`、`misc`、`optimize code` 等不看 diff 就不知所云的标题。
  - 禁止：`address review comments`、`fix lint`、`as requested`、`try again`、`按评审意见修改` 等对话/评审过程性提交进入主分支（PR 评审修改应在合并前通过 `fixup` / `squash` 压回对应功能 commit）。

**正例**：

- `feat(win32): 实现支持多屏虚拟桌面的 SendInput 鼠标键盘模拟`
- `fix(engine): 修复长延时等待期间无法毫秒级中断停止的问题`
- `chore(infra): 初始化 autoclicker 工程脚手架与贡献规范`
- `refactor: 统一快速连点与宏序列的停止条件判定逻辑`（跨模块省略 `scope`）

### 1.4 正文（Body）写「为什么」，不复述 Diff

- 代码 diff 已记录「改了什么（What）」，正文应说明 **为什么改（Why）**、**排除了哪些替代方案（Trade-offs）** 以及 **潜在副作用**。
- 按复杂度按需填写：单行改错或显而易见的改动无需强行凑正文；涉及边界绕过（workaround）、性能取舍或架构调整时**必须**写正文，且标题与正文之间空一行。

### 1.5 特殊提交与 Footer（Trailers）约定

| 场景 | 强制规则 |
|---|---|
| **破坏性变更** | **同时**在标题加 `!` 并在 Footer 写 `BREAKING CHANGE: <变更说明与迁移步骤>`，不得只标一个 `!` 了事 |
| **回滚（Revert）** | 标题写 `revert: <原 commit 标题>`，正文写明被回滚的完整 SHA 和回滚原因 |
| **Issue 关联** | 严格区分 `Fixes #123` / `Closes #123`（合并后自动关闭）与 `Refs: #123`（仅关联追踪，不触发自动关闭），避免拆分提交误关总需求单 |

破坏性变更示例：

```text
feat(storage)!: 升级预设配置文件结构至 v2 版本

为宏步骤新增单步启用开关与重复次数字段，旧版单层数组结构不再直接兼容。

BREAKING CHANGE: 旧版 config.json 需通过导入工具或按 v2 schema 迁移后使用。
```

### 1.6 AI 协作与信息安全红线

- **AI 归属标记策略**：本仓库统一**不保留/不追加** `Co-authored-by` Trailer，保持提交历史格式整洁一致。
- **信息安全**：严禁在提交信息中粘贴密钥、Token、内部敏感主机名或开发者本地绝对路径（如 `C:\Users\xxx\...`、`/Users/xxx/...`）。

---

## 2. 语义化版本规范（Semantic Versioning 2.0.0）

版本号格式为 `MAJOR.MINOR.PATCH`（如 `0.1.0`、`1.2.3`）：

- **`MAJOR`**：不兼容的配置格式 / 行为破坏性变更
- **`MINOR`**：向下兼容的功能性新增
- **`PATCH`**：向下兼容的问题修复
- **`0.y.z`（初始开发阶段）**：在 `1.0.0` 正式发布前，允许在 `0.y.z` 阶段快速迭代，每完成一个里程碑建议推进一次 `MINOR` 或打 Git Tag（如 `v0.2.0`）。

### 版本号同步位置

发版变更版本号时，以下位置必须保持一致：

1. `Cargo.toml` → `[package].version`
2. `assets/autoclicker.manifest` → `<assemblyIdentity version="X.Y.Z.0" ... />`
3. `CHANGELOG.md` → `## [X.Y.Z] - YYYY-MM-DD`

---

## 3. 变更日志规范（Keep a Changelog 1.1.0）

所有面向用户或开发者的显著变更均需记录在根目录 [CHANGELOG.md](CHANGELOG.md)：

- 开发过程中所有新改动先写入顶部的 `## [Unreleased]`。
- 严格使用 6 个标准分组（无内容则省略）：`Added`、`Changed`、`Deprecated`、`Removed`、`Fixed`、`Security`。
- 日期统一采用 ISO 8601 格式：`YYYY-MM-DD`。
- 发版时将 `## [Unreleased]` 下的条目迁移至新版本标题 `## [X.Y.Z] - YYYY-MM-DD`，并保留空的 `## [Unreleased]`。

---

## 4. 本地质量门禁

提交前必须运行以下命令，确保格式、静态检查与单元测试全部通过：

```powershell
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

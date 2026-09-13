# 九流 · 构建环境安装与整理 v0.2.0

Windows 开发环境资产扫描与生命周期管理工具。

技术栈：Tauri 2 + Rust + Vue 3 + TypeScript + Tailwind CSS 4 + shadcn 风格组件。

## v0.2.0 重点

在 v0.1.x 的只读资产扫描基础上加入“已安装环境 → 详情 → 管理”入口。

当前生命周期能力：

- 添加 / 移除当前用户 PATH。
- 添加 / 移除系统 PATH（需要 UAC）。
- 识别 MSI、QuietUninstallString、普通卸载器、AppX、便携式环境。
- 一键卸载：优先静默；无法可靠静默时可回退官方卸载界面。
- 彻底卸载：卸载后清理高置信度 PATH / 环境变量 / 卸载注册表残留，并把残留目录移动到事务隔离区，而不是立即永久删除。
- 便携式环境真实迁移：当前开放给明确可重定位的 PHP / Deno / Bun / Ninja，以及未来 DevEnv 托管环境；迁移会复制、校验、更新 PATH / 环境变量，再隔离旧目录。
- 每次写操作先显示执行计划，再由用户确认。
- 只有真正执行写操作时，才会按需创建 `%LOCALAPPDATA%\Jiuliu\DevEnv\transactions`。

## 安全边界

v0.2.0 不会对无法确认归属的共享组件做“模糊删除”。Visual Studio、Docker、Windows 系统组件等复杂安装器型环境不会被粗暴搬目录。它们的迁移需要对应 Provider 实现“保存状态 → 同版本卸载 → 新目录重装 → 恢复配置”。

“彻底卸载”仍然属于高风险操作，当前版本仅清理高置信度项目：

- 指向安装根目录的 PATH；
- 值明确位于安装根目录下的环境变量；
- 已确认对应的卸载注册表项；
- 卸载后仍残留的明确安装根目录。

共享 Visual C++ Runtime、名称相似但归属不确定的注册表项、其他程序共用目录不会自动删除。

## 一键构建

源码根目录只保留一个构建脚本：

```text
jiuliu-build.bat
```

双击后自动：

1. 检查 Node.js / pnpm / Rust。
2. 安装前端依赖。
3. 构建 release EXE。
4. 检查本机 Tauri NSIS 离线缓存；缓存完整时构建 Setup.exe，缺失时直接跳过，不反复联网下载。
5. 将结果复制到 `release-output` 并打开目录。

## 当前未完成

- Python / Node / Java / PHP 官方 Provider 安装器。
- 外部安装器型环境的自动“重装迁移”。
- DevEnv 托管 Runtime 的 shim / 项目级版本切换。
- 事务一键撤销 UI（当前已写入 transaction snapshot 与 quarantine，为后续 Undo 打基础）。
- 更完整的服务、计划任务、文件关联和 App Paths 残留分析。


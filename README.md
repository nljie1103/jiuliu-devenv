# 九流 · 构建环境安装与整理 v0.2.1

Windows 开发环境资产扫描与生命周期管理工具。

技术栈：Tauri 2 + Rust + Vue 3 + TypeScript + Tailwind CSS 4 + shadcn 风格组件。

## v0.2.1 重点

- **启动不再自动扫描。** 打开软件只加载 UI，只有用户点击“扫描环境 / 重新扫描”才开始读取系统开发资产。
- **扫描性能重构。** 不再为每个工具单独启动 `where.exe`；改为 Rust 直接解析 PATH，并对版本探测采用最多 4 路并发，避免全串行过慢，也避免几十个进程同时启动造成卡顿。
- 扫描任务改为后台 blocking task，避免阻塞 Tauri UI 线程；首页显示本次扫描耗时。
- Python / Node.js / Java / PHP / .NET / Go / Rust / Ruby / Deno / Bun 等**多版本并存属于正常开发需求，不扣健康分**。只有真实冲突、失效 PATH、错误环境变量等才扣分。
- Windows App Alias 在存在真实 Runtime 时只作为信息提示，不扣分；只有“仅有 Alias、没有真实 Runtime”时才算问题。
- 修复 Windows 子进程输出乱码：增加 UTF-16LE/BE 检测，并修正 `.cmd/.bat` 包装器调用，重点改善 WSL、VS Code、Cursor 等输出。
- ChatGPT / Codex 合并：桌面应用统一显示为 ChatGPT，Codex CLI 作为其配套工具，不再重复成两个软件。
- 扩充开发资产识别：VMware、VirtualBox、Wireshark、Fiddler、Charles Proxy、Burp Suite，以及 Npcap/WinPcap、Apple Mobile Device、Android USB/ADB 等开发驱动/服务。
- 修复 Visual Studio Build Tools 分类和 `Redistributable` 被误识别成 Redis 的假阳性。

在 v0.1.x 的只读资产扫描基础上继续保留“已安装环境 → 详情 → 管理”生命周期能力。

## 安全边界

v0.2.1 不会对无法确认归属的共享组件做“模糊删除”。Visual Studio、Docker、Windows 系统组件等复杂安装器型环境不会被粗暴搬目录。它们的迁移需要对应 Provider 实现“保存状态 → 同版本卸载 → 新目录重装 → 恢复配置”。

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
- 更完整的计划任务、文件关联、App Paths 与深度 PnP 驱动枚举。


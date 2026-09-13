# v0.2.2 开发说明

## 产品阶段

v0.1.x：开发资产扫描器。

v0.2.2：Environment Lifecycle Manager 基础版。

## 生命周期原则

- DevEnv 自己安装的环境：可完整记录文件、PATH、环境变量、注册表与事务，未来实现最完整的安装 / 重装 / 迁移 / 卸载 / 回滚。
- 外部环境：先识别安装类型和卸载策略，再决定能力；绝不默认拥有外部文件。
- 无法可靠静默卸载：允许用户选择回退官方卸载器，官方卸载结束后 DevEnv 再做高置信度残留处理。
- 复杂安装器型软件：不得直接 Move 文件夹伪装成迁移。

## v0.2.2 真实写操作

- 用户 PATH：直接通过 Windows Environment API（PowerShell / .NET）修改。
- 系统 PATH：按操作创建临时事务脚本并通过 UAC 提权；执行后删除临时脚本。
- 迁移：仅对明确可重定位的 portable 环境开放。
- 卸载：MSI / AppX / QuietUninstallString / 常见 Inno/NSIS 静默参数 / 官方卸载回退。
- 彻底卸载：先事务备份，再高置信度清理；目录进入 transactions/quarantine。

## 目录纪律

运行扫描不创建 DevEnv 自有业务目录。
只有执行实际写操作时才按需创建：

```text
%LOCALAPPDATA%\Jiuliu\DevEnv\transactions\<transaction-id>\
```

未来下载、缓存、staging、Environments 仍按“用到才创建”原则。

## 扫描策略（v0.2.2）

- 启动阶段零自动扫描；只有用户手动触发。
- PATH 命令解析由 Rust 直接完成，避免每个 ToolSpec 启动一个 `where.exe`。
- 版本探测使用最多 4 路并发；注册表 / AppX / SDK 等较重元数据收集最多 2 路并发，控制 CPU / 磁盘峰值。
- Windows App Alias 不执行。
- 扫描命令在 Tauri 后台 blocking task 中运行。
- 多 Runtime 版本不属于健康问题；健康度只评价真实故障和冲突：入口版本不一致、目录布局分散、PATH 重复/失效、用户/系统 PATH 重复、关键环境变量失效。
- 用户 PATH 与系统 PATH 分开读取；“未写系统 PATH”不是故障，重复写两个作用域才是问题。
- C 盘集中度只作为容量建议，不直接扣分。托管环境 / downloads / cache / staging 的规划目录优先建议非系统盘；配置、shim、事务和小日志仍放 LocalAppData。
- 普通扫描只做定向开发驱动/服务识别，不做全量 PnP/WMI 驱动遍历，避免低配电脑卡顿。

## 扫描器修复

- 子进程输出支持 UTF-16LE/BE 检测；`.cmd/.bat` 使用 `cmd /q /c call`，减少 VS Code / Cursor / WSL 乱码。
- ChatGPT 与桌面 Codex 合并为一个产品，Codex CLI 作为配套项。
- 增加 VMware、VirtualBox、Wireshark、Fiddler、Charles、Burp、Npcap/WinPcap、Apple Mobile Device、Android USB/ADB 等识别。
- Visual Studio Build Tools 归入 Toolchain / MSVC。
- Redis 识别改为严格规则，避免 Microsoft Visual C++ Redistributable 假阳性。

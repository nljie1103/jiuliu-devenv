# v0.2.0 开发说明

## 产品阶段

v0.1.x：开发资产扫描器。

v0.2.0：Environment Lifecycle Manager 基础版。

## 生命周期原则

- DevEnv 自己安装的环境：可完整记录文件、PATH、环境变量、注册表与事务，未来实现最完整的安装 / 重装 / 迁移 / 卸载 / 回滚。
- 外部环境：先识别安装类型和卸载策略，再决定能力；绝不默认拥有外部文件。
- 无法可靠静默卸载：允许用户选择回退官方卸载器，官方卸载结束后 DevEnv 再做高置信度残留处理。
- 复杂安装器型软件：不得直接 Move 文件夹伪装成迁移。

## v0.2.0 真实写操作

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

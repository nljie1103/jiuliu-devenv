# 九流 · 构建环境安装与整理 v0.1.9

Windows 开发环境资产扫描与后续统一管理工具。

## v0.1.9 重点

- 已安装环境与安装新环境统一采用六大分类：Runtime、Toolchain、IDE / 编辑器、AI 开发工具、基础开发工具、服务与 SDK。
- 已安装环境改为卡片网格，不再把所有 executable 纵向铺满页面；详情通过弹窗展开。
- 扫描范围扩大到 VS Code、Cursor、Visual Studio / Build Tools、Codex、Claude Code、ChatGPT、WorkBuddy、GitHub CLI、WSL、Docker、ADB、CUDA、数据库与云 CLI 等。
- Runtime 区分真实运行入口、Windows App Alias、配套工具、SDK / Runtime 组件与安装记录。
- PHP / Python 等“当前生效版本”严格按真实 PATH 入口优先级标记，不再按路径字母顺序误判。
- .NET 读取 SDK 与 Runtime 列表；Visual Studio / Build Tools 通过 `vswhere` 识别；Windows SDK 从 Windows Kits 目录识别。
- 扫描命令全部使用隐藏进程，不弹 CMD / PowerShell 窗口。
- 设置页新增“存储与目录规范”，透明显示软件可能使用的所有目录及生命周期。
- v0.1.9 仍为只读版本：不会创建 DevEnv 自己的 Environments / downloads / cache / staging / logs 等目录，也不会修改 PATH、注册表或删除外部环境。

## 当前运行时可能产生的目录

Tauri / WebView2 为显示桌面 UI，Windows 上可能自动创建框架数据目录：

```text
%LOCALAPPDATA%\org.jiuliu.devenv
```

软件会在设置页明确显示该目录是否存在。除此之外，v0.1.9 的扫描器不会创建 Jiuliu DevEnv 自有数据目录。

## v0.2 规划目录

```text
%LOCALAPPDATA%\Jiuliu\DevEnv\
├─ Environments\      # 托管 Runtime / Toolchain；可改到 D 盘
├─ shims\             # PATH 未来只加入这一处
├─ downloads\         # 官方包下载；默认安装成功后删除
├─ cache\             # 可安全清空的元数据缓存
├─ staging\           # 一次性解压/安装过渡目录
├─ transactions\      # 修改与回滚记录
└─ logs\              # 诊断与安装日志
```

原则：用到哪个目录才创建哪个目录；外部环境默认永不删除。

## 构建

已安装 Node.js、pnpm、Rust、MSVC Build Tools 和 Windows SDK 后，直接双击：

```text
jiuliu-build.bat
```

脚本会：

1. 检查 Node / pnpm / Rust。
2. `pnpm install`。
3. 构建 release EXE。
4. 检查 `%LOCALAPPDATA%\tauri\NSIS` 离线缓存。
5. 缓存完整才打 NSIS Setup；缓存不完整则直接跳过，不反复联网下载。
6. 输出到 `release-output`。


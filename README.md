# 九流 · 构建环境安装与整理

Windows 开发环境统一管理器。当前版本 **v0.1.0** 是安全的只读扫描版。

## 技术栈

- Tauri 2
- Rust
- Vue 3 + TypeScript
- Vite
- Tailwind CSS 4
- shadcn 风格组件结构
- Lucide Icons

## v0.1.0 已实现

- 左上角汉堡按钮，可展开/收起侧边栏
- 四个主页面：首页 / 已安装环境 / 安装新环境 / 设置
- Rust 原生扫描 Windows PATH 中的：
  - Python
  - Node.js
  - Java
  - PHP
  - Git
  - GCC / Clang / MSVC
  - CMake
  - Go
  - Rust
  - .NET
- JAVA_HOME 等环境变量读取
- PATH 重复项、失效项检查
- 多版本/多入口提示
- Microsoft Store Python Alias 提示
- 环境健康度
- 浅色 / 深色模式

> v0.1.0 不修改 PATH，不删除文件，不安装或卸载任何环境。

## Windows 构建依赖

1. Visual Studio Build Tools 2022
   - Desktop development with C++
   - MSVC v143
   - Windows 10/11 SDK
2. Rust stable MSVC toolchain
3. Node.js LTS
4. pnpm
5. Windows 11 通常已包含 WebView2 Runtime

## 第一次构建

在项目目录打开 PowerShell：

```powershell
pnpm install
pnpm tauri dev
```

确认软件正常后：

```powershell
pnpm tauri build
```

也可以直接双击：

- `开发运行.bat`
- `构建正式版.bat`

## 输出位置

应用程序：

```text
src-tauri\target\release\jiuliu-devenv.exe
```

NSIS 安装包：

```text
src-tauri\target\release\bundle\nsis\
```

## v0.2 计划

- Provider 体系
- Python / Node.js / Java / PHP 官方版本列表
- 官方源下载
- SHA256 / 签名校验
- 统一 Runtime 目录
- Shim 与全局版本切换
- 所有修改先生成变更计划
- Transaction / Undo 回滚

## 安全原则

任何未来的修改型功能都应遵循：

1. Scan
2. Plan
3. Preview changes
4. Create rollback record
5. Apply
6. Verify
7. Undo available

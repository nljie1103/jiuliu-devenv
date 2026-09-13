# 九流 · 构建环境安装与整理

Windows 开发环境统一管理器。当前版本 **v0.1.7** 仍为安全的只读扫描版。

## 技术栈

- Tauri 2
- Rust
- Vue 3 + TypeScript
- Vite
- Tailwind CSS 4
- shadcn 风格组件结构
- Lucide Icons (`@lucide/vue`)

## v0.1.7

- 保持四个主页面：首页 / 已安装环境 / 安装新环境 / 设置
- Rust 原生扫描 Python、Node.js、Java、PHP、Git、C/C++、CMake、Go、Rust、.NET
- JAVA_HOME 等环境变量读取
- PATH 重复项、失效项和多版本/多入口提示
- Microsoft Store Python Alias 提示
- 环境健康度与浅色/深色模式
- 修复 Tauri Windows 图标资源
- 项目版本号统一为 0.1.7
- pnpm 统一为 12.4.1
- Lucide Vue 迁移到 `@lucide/vue`
- **源码根目录只保留一个 `jiuliu-build.bat`**

> v0.1.7 不修改 PATH，不删除文件，不安装或卸载任何开发环境。

## Windows 构建依赖

当前测试环境：

1. Visual Studio Build Tools 2026
   - MSVC x64/x86 Build Tools
   - Windows 11 SDK
2. Rust stable MSVC toolchain (`x86_64-pc-windows-msvc`)
3. Node.js 24 LTS（包含 npm + Corepack）
4. pnpm 12.4.1（构建脚本会通过 Corepack 自动准备）
5. Windows 11 通常已包含 WebView2 Runtime

## 一键构建

解压源码后，直接双击：

```text
jiuliu-build.bat
```

它会依次：检查 Node / Rust / MSVC → 准备 pnpm → 安装依赖 → `pnpm tauri build` → 自动打开 NSIS 安装包目录。

## 输出位置

程序本体：

```text
src-tauri\target\release\jiuliu-devenv.exe
```

NSIS 安装包：

```text
src-tauri\target\release\bundle\nsis\
```

## 后续方向

v0.2 将开始加入 Provider 体系、官方版本列表、官方源下载、SHA256/签名校验、统一 Runtime 目录、Shim/版本切换，以及 Transaction/Undo 回滚。

### v0.1.7 build fix

pnpm 12 no longer reads `pnpm.onlyBuiltDependencies` from `package.json`. The project now stores this setting in `pnpm-workspace.yaml`, allowing the required `esbuild` postinstall script during a clean one-click build.

### v0.1.7 build fix
pnpm 12 no longer uses the old `onlyBuiltDependencies` configuration. The project now uses `allowBuilds: { esbuild: true }` in `pnpm-workspace.yaml` so a clean one-click build can install Vite/esbuild dependencies without interactive approval.

### v0.1.7 build fix
- Separate Tauri application compilation from NSIS packaging.
- Always produce a usable Windows EXE first with `tauri build --no-bundle`.
- NSIS bundling retries up to three times when GitHub downloads time out.
- A failed NSIS download no longer discards a successfully built application EXE.
- Build outputs are copied to the top-level `release-output` directory.

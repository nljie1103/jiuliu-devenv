<div align="center">

# 🧰 Jiuliu DevEnv

**九流 · 构建环境安装与整理**

面向 Windows 的开发环境资产扫描、诊断与生命周期管理工具。

[![版本](https://img.shields.io/badge/DevEnv-v0.2.2-7356d8?style=for-the-badge)](https://github.com/nljie1103/jiuliu-devenv)
[![平台](https://img.shields.io/badge/Windows-x64-0078D4?style=for-the-badge&logo=windows)](#-源码构建)

</div>

---

## ✨ 核心功能

| 模块 | v0.2.2 的能力 |
|:---|:---|
| 🔎 **环境发现** | 手动扫描 Runtime、Toolchain、IDE / 编辑器、AI 开发工具、基础开发工具、服务与 SDK |
| 📊 **健康度诊断** | 关注 PATH 重复、失效、版本入口冲突与目录布局，而不将多版本并存本身视为问题 |
| ⚡ **后台扫描** | 有界并发探测，避免启动即扫描和子进程闪窗 |
| 🧭 **生命周期管理** | 用户/系统 PATH、部分卸载策略和可重定位 portable 环境迁移 |
| 🗂️ **目录纪律** | 按需创建事务记录；外部资产不默认归本工具所有 |

> **历史源码提示：** 这是 2026-09-13 交付的早期版本。归档已核对源码文件与原包，不代表重新通过 Windows 实机功能或安全测试。卸载、迁移和系统 PATH 修改可能影响现有软件，请先备份；未经验证不要对重要系统执行写操作。

---

## 🚀 源码构建

需要 Windows、Node.js、pnpm、Rust、MSVC Build Tools、Windows SDK，以及 Tauri 所需 WebView2。

在仓库根目录检查并运行：

~~~bat
jiuliu-build.bat
~~~

历史脚本检查依赖、构建 release EXE，并在 NSIS 离线缓存完整时构建安装包；输出目录为 `release-output`。旧依赖未重新锁定，不保证当前网络环境下可重复构建。

## 🏗️ 技术栈与结构

| 层级 | 技术 |
|:---|:---|
| 桌面框架 | Tauri 2 |
| 系统操作 | Rust |
| 界面 | Vue 3、TypeScript、Tailwind CSS 4、shadcn 风格组件、Lucide |

~~~text
src/                       # Vue 界面与组件
src-tauri/                 # Rust 后端与 Tauri 配置
jiuliu-build.bat            # Windows 一键构建
PROJECT_NOTES.md            # 历史实现说明
~~~

## 🔒 管理安全与数据

扫描阶段不创建 DevEnv 自有业务目录。历史写操作会按需使用 `%LOCALAPPDATA%\Jiuliu\DevEnv\transactions\`；Tauri / WebView2 可能自行保存框架数据。完整的官方安装 Provider、复杂安装器迁移、托管 Runtime 的项目级切换和一键撤销 UI 尚未完成。

## 📝 版本

v0.2.2 为最后确认交付的正式历史源码。v0.3.0 属于后续规划，尚无历史发布包。历史版本的原始 README、代码和版本配置保留在各自的 Git Tag 中。

## 📄 授权

历史源码未发现独立 LICENSE 文件。本仓库不擅自指定开源许可证；第三方依赖遵循各自许可。

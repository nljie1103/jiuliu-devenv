@echo off
chcp 65001 >nul
setlocal EnableExtensions
cd /d "%~dp0"
title 九流 - 构建环境安装与整理 v0.1.2

echo ============================================================
echo   九流 - 构建环境安装与整理 v0.1.2
echo   正式版一键构建
echo ============================================================
echo.

where node >nul 2>nul || goto :missing_node
where corepack >nul 2>nul || goto :missing_corepack
where rustc >nul 2>nul || goto :missing_rust
where cargo >nul 2>nul || goto :missing_rust

set "VSWHERE=%ProgramFiles(x86)%\Microsoft Visual Studio\Installer\vswhere.exe"
if not exist "%VSWHERE%" goto :missing_msvc
for /f "usebackq delims=" %%I in (`"%VSWHERE%" -latest -products Microsoft.VisualStudio.Product.BuildTools -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath`) do set "BUILD_TOOLS=%%I"
if not defined BUILD_TOOLS goto :missing_msvc

echo [环境] Node.js:
node --version
if errorlevel 1 goto :fail

echo [环境] Rust:
rustc --version
if errorlevel 1 goto :fail

echo [环境] Build Tools: %BUILD_TOOLS%
echo.

echo [1/4] 启用 Corepack...
call corepack enable
if errorlevel 1 goto :fail

echo [2/4] 准备 pnpm 12.4.1...
call corepack prepare pnpm@12.4.1 --activate
if errorlevel 1 goto :fail

echo [3/4] 安装/校验项目依赖...
call pnpm install
if errorlevel 1 goto :fail

echo [4/4] 构建 Windows 正式版...
call pnpm tauri build
if errorlevel 1 goto :fail

echo.
echo ============================================================
echo   构建成功
echo ============================================================
echo.
echo 程序本体:
echo   %CD%\src-tauri\target\release\jiuliu-devenv.exe
echo.
echo NSIS 安装包目录:
echo   %CD%\src-tauri\target\release\bundle\nsis
echo.
if exist "%CD%\src-tauri\target\release\bundle\nsis" start "" "%CD%\src-tauri\target\release\bundle\nsis"
echo 已自动打开安装包目录。
echo.
pause
exit /b 0

:missing_node
echo [错误] 未检测到 Node.js。请安装 Node.js 24 LTS 后重试。
goto :fail

:missing_corepack
echo [错误] 未检测到 Corepack。请确认 Node.js 安装时包含 Corepack。
goto :fail

:missing_rust
echo [错误] 未检测到 Rust/Cargo。请通过 rustup 安装 stable-x86_64-pc-windows-msvc。
goto :fail

:missing_msvc
echo [错误] 未检测到带 MSVC x64/x86 工具的 Visual Studio Build Tools。
echo 当前项目需要 Visual Studio Build Tools 2026 + C++ Build Tools + Windows 11 SDK。
goto :fail

:fail
echo.
echo ============================================================
echo   构建失败
echo ============================================================
echo 请不要关闭窗口，把上方从第一条错误开始的完整内容发给我。
echo.
pause
exit /b 1

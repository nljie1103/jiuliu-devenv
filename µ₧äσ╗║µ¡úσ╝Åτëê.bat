@echo off
chcp 65001 >nul
setlocal
cd /d "%~dp0"

echo ========================================
echo 九流 - 构建环境安装与整理 / 正式构建
echo ========================================

where node >nul 2>nul || goto :missing_node
where pnpm >nul 2>nul || goto :missing_pnpm
where cargo >nul 2>nul || goto :missing_rust

if not exist node_modules (
  echo [1/3] 正在安装前端依赖...
  call pnpm install || goto :fail
) else (
  echo [1/3] 前端依赖已存在。
)

echo [2/3] 正在编译并打包 Windows 应用...
call pnpm tauri build || goto :fail

echo [3/3] 构建完成。
echo.
echo 程序本体通常位于:
echo   src-tauri\target\release\jiuliu-devenv.exe
echo.
echo NSIS 安装包通常位于:
echo   src-tauri\target\release\bundle\nsis\
echo.
pause
exit /b 0

:missing_node
echo [错误] 未检测到 Node.js。
goto :fail
:missing_pnpm
echo [错误] 未检测到 pnpm。请执行 npm install -g pnpm
goto :fail
:missing_rust
echo [错误] 未检测到 Rust/Cargo。
goto :fail
:fail
echo.
echo 构建失败。请把完整错误信息发给我。
pause
exit /b 1

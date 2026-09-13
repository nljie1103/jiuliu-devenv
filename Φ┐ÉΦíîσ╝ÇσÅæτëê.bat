@echo off
chcp 65001 >nul
setlocal
cd /d "%~dp0"

echo ========================================
echo 九流 - 构建环境安装与整理 v0.1.1
echo 运行开发版
echo ========================================
echo.

where node >nul 2>nul || goto :missing_node
where corepack >nul 2>nul || goto :missing_corepack
where cargo >nul 2>nul || goto :missing_rust

call corepack enable || goto :fail
where pnpm >nul 2>nul || goto :missing_pnpm
call pnpm install || goto :fail
call pnpm tauri dev || goto :fail
exit /b 0

:missing_node
echo [错误] 未检测到 Node.js。
goto :fail
:missing_corepack
echo [错误] 未检测到 Corepack。
goto :fail
:missing_pnpm
echo [错误] 未检测到 pnpm。
goto :fail
:missing_rust
echo [错误] 未检测到 Rust/Cargo。
goto :fail
:fail
echo.
echo 启动失败。请把完整错误信息发给我。
pause
exit /b 1

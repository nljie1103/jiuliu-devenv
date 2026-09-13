@echo off
chcp 65001 >nul
setlocal
cd /d "%~dp0"

echo ========================================
echo 九流 - 构建环境安装与整理 / 开发运行
echo ========================================

where pnpm >nul 2>nul || (
  echo [错误] 未检测到 pnpm。
  echo 请先执行: npm install -g pnpm
  pause
  exit /b 1
)

where cargo >nul 2>nul || (
  echo [错误] 未检测到 Rust/Cargo。
  echo 请先安装 rustup，并重新打开终端。
  pause
  exit /b 1
)

if not exist node_modules (
  echo [1/2] 正在安装前端依赖...
  call pnpm install || goto :fail
)

echo [2/2] 启动 Tauri 开发模式...
call pnpm tauri dev || goto :fail
exit /b 0

:fail
echo.
echo [失败] 请把上方完整错误信息发给我。
pause
exit /b 1

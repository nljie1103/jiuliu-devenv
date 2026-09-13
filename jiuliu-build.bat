@echo off
setlocal EnableExtensions
cd /d "%~dp0"
color 07
title Jiuliu Build - v0.1.4

echo ============================================================
echo   Jiuliu DevEnv v0.1.4 - Release Builder
echo ============================================================
echo.

echo [Check] Node.js
where node >nul 2>&1 || goto :missing_node
node --version || goto :failed
echo.

echo [Check] pnpm
where pnpm >nul 2>&1 || goto :missing_pnpm
call pnpm --version || goto :failed
echo.

echo [Check] Rust
where rustc >nul 2>&1 || goto :missing_rust
where cargo >nul 2>&1 || goto :missing_rust
rustc --version || goto :failed
cargo --version || goto :failed
echo.

echo [1/2] Installing project dependencies...
call pnpm install
if errorlevel 1 goto :failed
echo.

echo [2/2] Building Windows release...
call pnpm tauri build
if errorlevel 1 goto :failed
echo.

echo ============================================================
echo   BUILD SUCCESS
echo ============================================================
echo.
echo App executable:
echo   %CD%\src-tauri\target\release\jiuliu-devenv.exe
echo.
echo Installer directory:
echo   %CD%\src-tauri\target\release\bundle\nsis
echo.
if exist "%CD%\src-tauri\target\release\bundle\nsis" start "" "%CD%\src-tauri\target\release\bundle\nsis"
pause
exit /b 0

:missing_node
echo.
echo ERROR: Node.js was not found in PATH.
echo Install Node.js LTS and open a new terminal.
goto :failed

:missing_pnpm
echo.
echo ERROR: pnpm was not found in PATH.
echo Run: corepack enable
echo Then open a new terminal and try again.
goto :failed

:missing_rust
echo.
echo ERROR: Rust or Cargo was not found in PATH.
echo Install Rust using rustup with the MSVC toolchain.
goto :failed

:failed
echo.
echo ============================================================
echo   BUILD FAILED
echo ============================================================
echo Copy the first error line and the lines below it to ChatGPT.
echo.
pause
exit /b 1

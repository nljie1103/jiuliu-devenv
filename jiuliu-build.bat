@echo off
setlocal EnableExtensions
cd /d "%~dp0"
color 07
title Jiuliu Build - v0.2.2

set "APP_EXE=%CD%\src-tauri\target\release\jiuliu-devenv.exe"
set "OUTPUT_DIR=%CD%\release-output"
set "NSIS_DIR=%CD%\src-tauri\target\release\bundle\nsis"
set "TAURI_NSIS=%LOCALAPPDATA%\tauri\NSIS"

if not exist "%OUTPUT_DIR%" mkdir "%OUTPUT_DIR%"

echo ============================================================
echo   Jiuliu DevEnv v0.2.2 - Release Builder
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

echo [1/3] Installing project dependencies...
call pnpm install
if errorlevel 1 goto :failed
echo.

echo [2/3] Building application executable...
call pnpm tauri build --no-bundle
if errorlevel 1 goto :failed
if not exist "%APP_EXE%" goto :missing_exe
copy /Y "%APP_EXE%" "%OUTPUT_DIR%\Jiuliu-DevEnv-v0.2.2.exe" >nul
if errorlevel 1 goto :failed
echo [OK] Application executable created.
echo     %OUTPUT_DIR%\Jiuliu-DevEnv-v0.2.2.exe
echo.

echo [3/3] Checking offline NSIS cache...
if not exist "%TAURI_NSIS%\makensis.exe" goto :skip_nsis
if not exist "%TAURI_NSIS%\Bin\makensis.exe" goto :skip_nsis
if not exist "%TAURI_NSIS%\Include\MUI2.nsh" goto :skip_nsis
if not exist "%TAURI_NSIS%\Stubs\lzma-x86-unicode" goto :skip_nsis
if not exist "%TAURI_NSIS%\Plugins\x86-unicode\additional\nsis_tauri_utils.dll" goto :skip_nsis
echo [OK] Offline NSIS cache found.
echo [NSIS] Building installer without downloading NSIS tools...
call pnpm tauri bundle --bundles nsis
if errorlevel 1 goto :nsis_failed
for %%F in ("%NSIS_DIR%\*.exe") do copy /Y "%%~fF" "%OUTPUT_DIR%\%%~nxF" >nul
goto :success

:skip_nsis
echo [SKIP] Offline NSIS cache is incomplete or missing.
echo        Application EXE is already built successfully.
echo        Expected cache: %TAURI_NSIS%
goto :success

:nsis_failed
echo [WARN] NSIS installer bundling failed.
echo        The application EXE is still valid and has been copied to release-output.
goto :success

:success
echo.
echo ============================================================
echo   BUILD SUCCESS
echo ============================================================
echo.
echo Output directory:
echo   %OUTPUT_DIR%
start "" "%OUTPUT_DIR%"
pause
exit /b 0

:missing_node
echo.
echo ERROR: Node.js was not found in PATH.
goto :failed

:missing_pnpm
echo.
echo ERROR: pnpm was not found in PATH.
echo Run: corepack enable
goto :failed

:missing_rust
echo.
echo ERROR: Rust or Cargo was not found in PATH.
goto :failed

:missing_exe
echo.
echo ERROR: Tauri reported success but the application EXE was not found:
echo   %APP_EXE%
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

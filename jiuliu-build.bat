@echo off
setlocal EnableExtensions EnableDelayedExpansion
cd /d "%~dp0"
color 07
title Jiuliu Build - v0.1.8

set "APP_EXE=%CD%\src-tauri\target\release\jiuliu-devenv.exe"
set "OUTPUT_DIR=%CD%\release-output"
set "NSIS_DIR=%CD%\src-tauri\target\release\bundle\nsis"

if not exist "%OUTPUT_DIR%" mkdir "%OUTPUT_DIR%"

echo ============================================================
echo   Jiuliu DevEnv v0.1.8 - Release Builder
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
copy /Y "%APP_EXE%" "%OUTPUT_DIR%\Jiuliu-DevEnv-v0.1.8.exe" >nul
if errorlevel 1 goto :failed
echo [OK] Application executable created.
echo     %OUTPUT_DIR%\Jiuliu-DevEnv-v0.1.8.exe
echo.

echo [3/3] Building NSIS installer...
set /a BUNDLE_TRY=1

:bundle_try
echo [NSIS] Attempt !BUNDLE_TRY! of 3...
rem Rebuild the plain executable before every bundle attempt because Tauri patches it during NSIS bundling.
call pnpm tauri build --no-bundle
if errorlevel 1 goto :bundle_retry_or_finish
call pnpm tauri bundle --bundles nsis
if not errorlevel 1 goto :bundle_success

:bundle_retry_or_finish
if !BUNDLE_TRY! GEQ 3 goto :bundle_network_failed
set /a BUNDLE_TRY+=1
echo [WARN] NSIS bundling failed. Retrying in 5 seconds...
timeout /t 5 /nobreak >nul
goto :bundle_try

:bundle_success
for %%F in ("%NSIS_DIR%\*.exe") do (
  copy /Y "%%~fF" "%OUTPUT_DIR%\%%~nxF" >nul
)
echo.
echo ============================================================
echo   BUILD SUCCESS
echo ============================================================
echo.
echo Application executable:
echo   %OUTPUT_DIR%\Jiuliu-DevEnv-v0.1.8.exe
echo.
echo NSIS installer:
for %%F in ("%OUTPUT_DIR%\*setup*.exe") do echo   %%~fF
for %%F in ("%OUTPUT_DIR%\*.exe") do if /I not "%%~nxF"=="Jiuliu-DevEnv-v0.1.8.exe" echo   %%~fF
start "" "%OUTPUT_DIR%"
pause
exit /b 0

:bundle_network_failed
echo.
echo ============================================================
echo   EXE BUILD SUCCESS - INSTALLER DOWNLOAD FAILED
echo ============================================================
echo.
echo The application EXE was built successfully:
echo   %OUTPUT_DIR%\Jiuliu-DevEnv-v0.1.8.exe
echo.
echo Only the NSIS installer step failed after 3 attempts.
echo Tauri downloads NSIS tools from GitHub on the first bundle.
echo This is usually a network or proxy timeout, not a code build error.
echo You can run jiuliu-build.bat again later to retry the installer.
echo.
start "" "%OUTPUT_DIR%"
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

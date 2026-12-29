@echo off
setlocal EnableExtensions
cd /d "%~dp0"
title Project AOne - Install

rem End-user installation consumes a prebuilt NSIS package. It never invokes
rem Cargo, npm, Rust, MSVC, Visual Studio Installer, or the developer build.
set "INSTALLER="
if exist "%~dp0AOne-Setup.exe" set "INSTALLER=%~dp0AOne-Setup.exe"
if not defined INSTALLER if exist "%~dp0dist\AOne-Setup.exe" set "INSTALLER=%~dp0dist\AOne-Setup.exe"
if not defined INSTALLER (
  for %%F in ("%~dp0ui\src-tauri\target\release\bundle\nsis\*-setup.exe") do (
    if exist "%%~fF" if not defined INSTALLER set "INSTALLER=%%~fF"
  )
)

if not defined INSTALLER (
  echo.
  echo [ERROR] The prebuilt AOne installer was not found.
  echo.
  echo Download AOne-Setup.exe from the newest release:
  echo https://github.com/alizesta/AOne/releases
  echo.
  echo Place AOne-Setup.exe beside this script, then run install.bat again.
  echo.
  echo Developers building from source should run build_aone.bat separately.
  echo That build-only workflow requires the Rust and Node.js toolchains.
  echo.
  pause
  exit /b 1
)

rem Preserve the existing user-selected data root across installs and updates.
rem The Rust desktop host reads this exact pointer at startup:
rem %LOCALAPPDATA%\ProjectKira\install_path.txt
set "KIRA_INSTALL_STATE=%LOCALAPPDATA%\ProjectKira"
set "KIRA_INSTALL_PATH_FILE=%KIRA_INSTALL_STATE%\install_path.txt"
if not exist "%KIRA_INSTALL_STATE%" mkdir "%KIRA_INSTALL_STATE%"
if errorlevel 1 goto fail
if exist "%KIRA_INSTALL_PATH_FILE%" set /p "KIRA_DATA_DIR="<"%KIRA_INSTALL_PATH_FILE%"

rem Recover data roots used by older releases before asking the user.
if not defined KIRA_DATA_DIR if exist "A:\Project KIRA\Kira Attachments\settings.json" set "KIRA_DATA_DIR=A:\Project KIRA\Kira Attachments"
if not defined KIRA_DATA_DIR if exist "A:\Project KIRA\Kira Attachments\huggingface" set "KIRA_DATA_DIR=A:\Project KIRA\Kira Attachments"
if not defined KIRA_DATA_DIR if exist "%LOCALAPPDATA%\AOne\settings.json" set "KIRA_DATA_DIR=%LOCALAPPDATA%\AOne"
if not defined KIRA_DATA_DIR if exist "%LOCALAPPDATA%\AOne\huggingface" set "KIRA_DATA_DIR=%LOCALAPPDATA%\AOne"
if not defined KIRA_DATA_DIR if exist "%~dp0data\settings.json" set "KIRA_DATA_DIR=%~dp0data"

if defined KIRA_DATA_DIR goto save_data_path
if exist "A:\" (
  set "KIRA_DEFAULT_DATA_DIR=A:\Project KIRA\Kira Attachments"
) else (
  set "KIRA_DEFAULT_DATA_DIR=%LOCALAPPDATA%\ProjectKira\Data"
)
echo First installation. Choose the permanent data folder:
echo   [1] Default: %KIRA_DEFAULT_DATA_DIR%
echo   [2] Choose a custom folder
choice /C 12 /N /M "Select [1/2]: "
if errorlevel 2 goto choose_custom
set "KIRA_DATA_DIR=%KIRA_DEFAULT_DATA_DIR%"
goto save_data_path

:choose_custom
echo.
set /p "KIRA_DATA_DIR=Enter the full folder path: "
if not defined KIRA_DATA_DIR goto fail

:save_data_path
if not exist "%KIRA_DATA_DIR%" mkdir "%KIRA_DATA_DIR%"
if errorlevel 1 goto fail
powershell -NoProfile -Command "[IO.File]::WriteAllText($env:KIRA_INSTALL_PATH_FILE, $env:KIRA_DATA_DIR)"
if errorlevel 1 goto fail

echo.
echo AOne data, settings, chats and model downloads:
echo   %KIRA_DATA_DIR%
echo This location is remembered for future updates.
echo.
echo Installing AOne from the prebuilt package:
echo   %INSTALLER%
echo.
echo No compiler or Visual Studio installation is required on this PC.
start /wait "" "%INSTALLER%"
set "INSTALL_RESULT=%ERRORLEVEL%"
if not "%INSTALL_RESULT%"=="0" (
  echo.
  echo [ERROR] AOne installer exited with code %INSTALL_RESULT%.
  goto fail
)
echo.
echo [SUCCESS] AOne installer completed.
exit /b 0

:fail
echo.
echo SETUP DID NOT COMPLETE. Copy the error text above for troubleshooting.
if not defined KIRA_NO_PAUSE pause
exit /b 1

@echo off
setlocal enabledelayedexpansion
rem uwuplsplay installer - registers/unregisters the .uwuplsplay file type
rem and the uwupls: URL protocol handler for the current user (HKCU, no
rem admin rights required).

set "BIN=%~dp0uwuplsplay.exe"
if not exist "%BIN%" set "BIN=%~dp0uwuplsplay-windows.exe"

:menu
echo.
echo   uwuplsplay installer
echo.
echo   [1] install    register .uwuplsplay and uwupls: handlers
echo   [2] uninstall  remove handlers and registrations
echo   [0] exit
echo.
set "choice="
set /p choice="  choice: "

if "%choice%"=="1" goto install
if "%choice%"=="2" goto uninstall
if "%choice%"=="0" goto end
if "%choice%"=="" goto end
echo   invalid option
goto menu

:install
if not exist "%BIN%" (
    echo   ! could not find uwuplsplay.exe in %~dp0
    set /p BIN="  enter full path to uwuplsplay.exe: "
    if not exist "!BIN!" (
        echo   binary not found, aborting.
        goto menu
    )
)

echo   using binary: %BIN%

rem -- register the uwupls: protocol --
reg add "HKCU\Software\Classes\uwupls" /ve /d "URL:uwupls Protocol" /f >nul
reg add "HKCU\Software\Classes\uwupls" /v "URL Protocol" /t REG_SZ /d "" /f >nul
reg add "HKCU\Software\Classes\uwupls\shell\open\command" /ve /d "\"%BIN%\" \"%%1\"" /f >nul
echo   - registered uwupls: protocol

rem -- register the .uwuplsplay file association --
reg add "HKCU\Software\Classes\.uwuplsplay" /ve /d "uwuplsplay.file" /f >nul
reg add "HKCU\Software\Classes\uwuplsplay.file" /ve /d "uwuplsplay stream link" /f >nul
reg add "HKCU\Software\Classes\uwuplsplay.file\shell\open\command" /ve /d "\"%BIN%\" \"%%1\"" /f >nul
echo   - registered .uwuplsplay file association

echo.
echo   done! .uwuplsplay files and uwupls: links now open with uwuplsplay.
goto menu

:uninstall
reg delete "HKCU\Software\Classes\uwupls" /f >nul 2>&1
reg delete "HKCU\Software\Classes\.uwuplsplay" /f >nul 2>&1
reg delete "HKCU\Software\Classes\uwuplsplay.file" /f >nul 2>&1
echo   - removed registry entries

set "rmcfg="
set /p rmcfg="  remove config directory %APPDATA%\uwuplsplay? [y/N]: "
if /i "%rmcfg%"=="y" (
    rmdir /s /q "%APPDATA%\uwuplsplay" 2>nul
    echo   - removed config directory
)

echo.
echo   done! uwuplsplay handlers have been removed.
echo   the binary itself was not removed.
goto menu

:end
endlocal

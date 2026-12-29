@echo off
setlocal EnableExtensions
cd /d "%~dp0"

where cargo >nul 2>&1
if errorlevel 1 (
 echo Install Rust stable 1.97 or newer and Microsoft C++ Build Tools. See README.md.
 exit /b 1
)

where candle.exe >nul 2>&1
if errorlevel 1 (
 echo WiX Toolset v3 is required to build the MSI installer.
 echo Install WiX Toolset 3.14.1 and make sure candle.exe and light.exe are on PATH.
 exit /b 1
)
where light.exe >nul 2>&1
if errorlevel 1 (
 echo WiX Toolset linker light.exe was not found on PATH.
 exit /b 1
)

where cargo-packager >nul 2>&1
if errorlevel 1 (
 echo Installing cargo-packager 0.11.8...
 cargo install cargo-packager --version 0.11.8 --locked
 if errorlevel 1 exit /b 1
)

echo Applying Bird Client artwork to all bundled versions...
where py >nul 2>&1
if errorlevel 1 (
 python tools\apply_brand.py
) else (
 py -3 tools\apply_brand.py
)
if errorlevel 1 exit /b 1

set SQLX_OFFLINE=true
cargo build --locked --release --bin birdclient_app
if errorlevel 1 exit /b 1

if exist dist rmdir /s /q dist
mkdir dist
copy /Y "target\release\birdclient_app.exe" "dist\Bird.exe" >nul
if errorlevel 1 exit /b 1

rem Package the same native Rust executable into both Windows installer formats.
cargo packager --release -p birdclient_app --formats nsis,wix
if errorlevel 1 exit /b 1

set "FOUND_SETUP="
set "FOUND_MSI="
rem cargo-packager 0.11.8 writes Windows packages directly under target\release.
rem Search recursively so this also works if a later version uses a bundle subfolder.
for /r "target\release" %%F in (*-setup.exe) do (
 copy /Y "%%F" "dist\Bird-Setup.exe" >nul
 if errorlevel 1 exit /b 1
 set "FOUND_SETUP=1"
)
for /r "target\release" %%F in (*.msi) do (
 copy /Y "%%F" "dist\Bird.msi" >nul
 if errorlevel 1 exit /b 1
 set "FOUND_MSI=1"
)

if not defined FOUND_SETUP (
 echo NSIS setup.exe was not generated.
 exit /b 1
)
if not defined FOUND_MSI (
 echo WiX MSI installer was not generated.
 exit /b 1
)

echo.
echo Bird Client build complete:
echo   dist\Bird.exe        - standalone Rust application
echo   dist\Bird-Setup.exe  - NSIS installer
echo   dist\Bird.msi        - Windows Installer package
exit /b 0

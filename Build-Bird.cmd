@echo off
setlocal
cd /d "%~dp0"
where cargo >nul 2>&1
if errorlevel 1 (
 echo Install Rust stable 1.97 or newer and Microsoft C++ Build Tools. See README.md.
 exit /b 1
)
set SQLX_OFFLINE=true
cargo build --locked --release --bin oneclient_app
if errorlevel 1 exit /b 1
if not exist dist mkdir dist
copy /Y "target\release\oneclient_app.exe" "dist\Bird.exe" >nul
if errorlevel 1 exit /b 1
echo Created dist\Bird.exe

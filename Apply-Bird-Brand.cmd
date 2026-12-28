@echo off
cd /d "%~dp0"
where py >nul 2>&1
if errorlevel 1 (
 python tools\apply_brand.py
) else (
 py -3 tools\apply_brand.py
)
if errorlevel 1 (
 echo Update failed. Check Python 3 and the BirdPlus JARs.
 pause
 exit /b 1
)
echo Bird Client artwork ready. Rebuild with Build-Bird.cmd.
pause

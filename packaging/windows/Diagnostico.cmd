@echo off
start "" /wait "%~dp0SkyLauncher.exe" --diagnostics --debug
set "result=%ERRORLEVEL%"
echo.
echo Codigo de salida: %result%
echo Logs: %LOCALAPPDATA%\SkyLauncher\logs\
pause
exit /b %result%

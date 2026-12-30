@echo off
rem Adds the LexiDrift keyboard to Windows, or takes it away.
rem   install.cmd on
rem   install.cmd off
setlocal
if /i "%~1"=="on" (
    call "%~dp0windows\install.cmd"
    exit /b
)
if /i "%~1"=="off" (
    call "%~dp0windows\uninstall.cmd"
    exit /b
)
echo install.cmd on     adds the LexiDrift keyboard to Windows
echo install.cmd off    takes it away
exit /b 1

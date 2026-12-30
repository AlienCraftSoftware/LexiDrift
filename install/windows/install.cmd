@echo off
rem Builds the LexiDrift keyboard and adds it to Windows, for 64-bit programs.
rem Windows asks for an administrator, because every program will load it.
setlocal
set "ROOT=%~dp0..\..\"
set "FOLDER=%ProgramFiles%\LexiDrift"
set "FILE=%FOLDER%\lexidrift_keyboard.dll"
if "%~1"=="as-administrator" goto :administrator

cargo build --release -p lexidrift-windows --manifest-path "%ROOT%drivers\windows\Cargo.toml"
if errorlevel 1 goto :failed
powershell -NoProfile -Command "try { exit (Start-Process -FilePath $env:ComSpec -ArgumentList ('/c \"\"{0}\" as-administrator\"' -f '%~f0') -Verb RunAs -Wait -PassThru).ExitCode } catch { exit 1 }"
if errorlevel 1 goto :failed
echo.
echo LexiDrift is added. Press Windows + Space and choose LexiDrift.
echo Programs that are open now need to be started again first.
echo To take it away: install\install.cmd off
pause
exit /b 0

:administrator
if not exist "%FOLDER%" mkdir "%FOLDER%"
del /q "%FOLDER%\*.old" 2>nul
rem Open programs keep the old file in use. It can be renamed, but not replaced.
if exist "%FILE%" ren "%FILE%" "lexidrift_keyboard.%RANDOM%.old"
copy /y "%ROOT%target\release\lexidrift_keyboard.dll" "%FILE%" >nul || exit /b 1
"%SystemRoot%\System32\regsvr32.exe" /s "%FILE%"
exit /b %errorlevel%

:failed
echo.
echo LexiDrift was not added. The reason may be above.
pause
exit /b 1

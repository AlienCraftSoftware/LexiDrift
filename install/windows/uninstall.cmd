@echo off
rem Takes the LexiDrift keyboard away from Windows. Your rounds and corrections stay.
setlocal
set "FOLDER=%ProgramFiles%\LexiDrift"
set "FILE=%FOLDER%\lexidrift_keyboard.dll"
if "%~1"=="as-administrator" goto :administrator

if not exist "%FILE%" (
    echo The LexiDrift keyboard is not installed.
    pause
    exit /b 0
)
powershell -NoProfile -Command "try { exit (Start-Process -FilePath $env:ComSpec -ArgumentList ('/c \"\"{0}\" as-administrator\"' -f '%~f0') -Verb RunAs -Wait -PassThru).ExitCode } catch { exit 1 }"
if errorlevel 1 (
    echo LexiDrift was not taken away.
    pause
    exit /b 1
)
echo LexiDrift is taken away. Programs that are open now let go of it when you close them.
pause
exit /b 0

:administrator
"%SystemRoot%\System32\regsvr32.exe" /s /u "%FILE%"
if errorlevel 1 exit /b 1
rem Open programs may still use the file. It can be renamed, but not deleted.
del /q "%FOLDER%\*.old" 2>nul
del /q "%FILE%" 2>nul
if exist "%FILE%" ren "%FILE%" "lexidrift_keyboard.%RANDOM%.old"
rmdir "%FOLDER%" 2>nul
exit /b 0

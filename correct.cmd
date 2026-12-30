@echo off
rem Corrects text with your own LexiDrift profile.
rem   correct.cmd teh dog                      a few words
rem   correct.cmd < letter.txt > fixed.txt     a whole file, saved as UTF-8
rem   correct.cmd --layout ar-windows-101 ...  another keyboard
setlocal
cargo build --quiet --release -p lexidrift-correct --manifest-path "%~dp0Cargo.toml" <nul
if errorlevel 1 exit /b 1
"%~dp0target\release\lexidrift-correct.exe" %*

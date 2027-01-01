@echo off
rem Builds the test as one file that also runs on a computer without Rust: target\lexidrift-programs.exe
rem Only for your own test computer: the file holds folder names of this computer.
setlocal
set "ROOT=%~dp0..\..\"
rem The Microsoft runtime goes inside, because not every computer has it.
set "RUSTFLAGS=-Ctarget-feature=+crt-static"
cargo build --release --locked -p lexidrift-programs --manifest-path "%ROOT%Cargo.toml" --target x86_64-pc-windows-msvc
if errorlevel 1 exit /b 1
copy /y "%ROOT%target\x86_64-pc-windows-msvc\release\lexidrift-programs.exe" "%ROOT%target\lexidrift-programs.exe" >nul
if errorlevel 1 exit /b 1
echo Ready: target\lexidrift-programs.exe

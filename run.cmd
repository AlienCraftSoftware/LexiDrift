@echo off
rem Builds LexiDrift if anything changed, then starts it.
rem   run.cmd                    your own typing data
rem   run.cmd --data <folder>    another data folder
setlocal
echo Getting LexiDrift ready. The first time takes a few minutes.
cargo build --release -p lexidrift-desktop --manifest-path "%~dp0Cargo.toml"
if errorlevel 1 (
    echo.
    echo LexiDrift did not start. The reason is above.
    echo If it is open already, close it and try again. With an icon by the clock, choose Quit there. It also needs Rust: https://rustup.rs
    pause
    exit /b 1
)
start "" "%~dp0target\release\lexidrift.exe" %*

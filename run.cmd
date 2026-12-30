@echo off
rem Builds LexiDrift if anything changed, then starts it.
rem   run.cmd                    your own typing data
rem   run.cmd --data <folder>    another data folder
rem   run.cmd --playground       straight to Try it, to test the corrections
setlocal
echo Getting LexiDrift ready. The first time takes a few minutes.
cargo build --release -p lexidrift-desktop --manifest-path "%~dp0Cargo.toml"
if errorlevel 1 (
    echo.
    echo LexiDrift did not start. The reason is above.
    echo If it still runs by the clock, right-click its icon, choose Quit and try again. It also needs Rust: https://rustup.rs
    pause
    exit /b 1
)
start "" "%~dp0target\release\lexidrift.exe" %*

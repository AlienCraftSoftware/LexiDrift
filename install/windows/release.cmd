@echo off
rem Makes the installer, target\LexiDrift-<version>-x64.msi. The version is in Cargo.toml.
rem It installs and publishes nothing. Needs WiX 5: https://wixtoolset.org
cargo run --quiet -p lexidrift-release --manifest-path "%~dp0..\..\Cargo.toml"

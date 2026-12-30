@echo off
rem Starts install\install.cmd. Without this file, Windows may run another program's install.cmd from the PATH.
call "%~dp0install\install.cmd" %*

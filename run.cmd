@echo off
rem Refresh PATH from the persisted user value, then run the demo.
rem Works even if this window was opened before Rust was installed.
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0run.ps1" %*

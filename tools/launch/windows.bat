@echo off
setlocal
chcp 65001 >nul
cd /d "%~dp0"
komersant.exe
set s=%errorlevel%
if "%s%"=="0" exit /b 0
echo.
echo Гра завершилася з помилкою (%s%). Якщо вікно замале, розтягніть його щонайменше до 80 × 25 і запустіть гру знову.
echo Натисніть Enter, щоб вийти.
set /p _=
exit /b %s%

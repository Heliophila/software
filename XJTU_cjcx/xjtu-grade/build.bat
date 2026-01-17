@echo off
echo Setting up Visual Studio environment...
call "C:\Program Files\Microsoft Visual Studio\2022\Community\VC\Auxiliary\Build\vcvars64.bat"
echo.
echo Building Tauri app...
cd /d "%~dp0"
npm run tauri build
echo.
echo Build completed!
pause

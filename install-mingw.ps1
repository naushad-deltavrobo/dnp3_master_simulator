# Install MinGW-w64 for building Rust projects on Windows
# Run this script as Administrator

Write-Host "=== DNP3 Master Test Build Setup ===" -ForegroundColor Cyan
Write-Host ""

# Check if running as administrator
$isAdmin = ([Security.Principal.WindowsPrincipal] [Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)

if (-not $isAdmin) {
    Write-Host "WARNING: This script should be run as Administrator for best results." -ForegroundColor Yellow
    Write-Host "Right-click PowerShell and select 'Run as Administrator'" -ForegroundColor Yellow
    Write-Host ""
}

# Check if Chocolatey is installed
$chocoInstalled = Get-Command choco -ErrorAction SilentlyContinue

if ($chocoInstalled) {
    Write-Host "[1/3] Chocolatey found. Installing MinGW..." -ForegroundColor Green
    choco install mingw -y
    
    if ($LASTEXITCODE -eq 0) {
        Write-Host "[2/3] MinGW installed successfully!" -ForegroundColor Green
        
        # Add Rust target
        Write-Host "[3/3] Adding Rust GNU target..." -ForegroundColor Green
        rustup target add x86_64-pc-windows-gnu
        
        Write-Host ""
        Write-Host "=== Setup Complete! ===" -ForegroundColor Green
        Write-Host ""
        Write-Host "You can now build the project with:" -ForegroundColor Cyan
        Write-Host "  cargo build --release --target x86_64-pc-windows-gnu" -ForegroundColor Yellow
        Write-Host ""
        Write-Host "Note: You may need to restart your terminal for PATH changes to take effect." -ForegroundColor Yellow
    } else {
        Write-Host "ERROR: Failed to install MinGW" -ForegroundColor Red
        exit 1
    }
} else {
    Write-Host "Chocolatey not found. Here are your options:" -ForegroundColor Yellow
    Write-Host ""
    Write-Host "=== Option 1: Install via Chocolatey (Recommended) ===" -ForegroundColor Cyan
    Write-Host "1. Install Chocolatey first:" -ForegroundColor White
    Write-Host "   Set-ExecutionPolicy Bypass -Scope Process -Force; [System.Net.ServicePointManager]::SecurityProtocol = [System.Net.ServicePointManager]::SecurityProtocol -bor 3072; iex ((New-Object System.Net.WebClient).DownloadString('https://community.chocolatey.org/install.ps1'))" -ForegroundColor Gray
    Write-Host ""
    Write-Host "2. Then run this script again" -ForegroundColor White
    Write-Host ""
    Write-Host "=== Option 2: Install MSYS2 Manually ===" -ForegroundColor Cyan
    Write-Host "1. Download MSYS2 from: https://www.msys2.org/" -ForegroundColor White
    Write-Host "2. Install it to C:\msys64" -ForegroundColor White
    Write-Host "3. Open MSYS2 terminal and run:" -ForegroundColor White
    Write-Host "   pacman -S mingw-w64-x86_64-gcc" -ForegroundColor Gray
    Write-Host "4. Add to PATH: C:\msys64\mingw64\bin" -ForegroundColor White
    Write-Host "5. Run: rustup target add x86_64-pc-windows-gnu" -ForegroundColor White
    Write-Host ""
    Write-Host "=== Option 3: Use Visual Studio Build Tools (Alternative) ===" -ForegroundColor Cyan
    Write-Host "1. Download from: https://visualstudio.microsoft.com/downloads/" -ForegroundColor White
    Write-Host "2. Install 'Desktop development with C++'" -ForegroundColor White
    Write-Host "3. Then build with:" -ForegroundColor White
    Write-Host "   cargo build --release" -ForegroundColor Gray
    Write-Host ""
}

Write-Host "Press any key to exit..."
$null = $Host.UI.RawUI.ReadKey("NoEcho,IncludeKeyDown")

# Run from a Noctave source checkout or extracted source archive.
param([string]$MsysRoot = 'C:\msys64')
$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot
$bash = Join-Path $MsysRoot 'usr\bin\bash.exe'
if (!(Test-Path -LiteralPath $bash)) {
    if (!(Get-Command winget -ErrorAction SilentlyContinue)) {
        throw 'Install MSYS2 from https://www.msys2.org/ and run this command again.'
    }
    winget install --exact --id MSYS2.MSYS2 --source winget --location $MsysRoot
    if ($LASTEXITCODE -or !(Test-Path -LiteralPath $bash)) {
        throw 'MSYS2 installation failed. For an existing installation, specify -MsysRoot.'
    }
}
$env:MSYSTEM = 'UCRT64'
$env:CHERE_INVOKING = '1'
function Invoke-UcrtShell([string]$Command) {
    & $bash --login -c $Command
    if ($LASTEXITCODE) { throw "MSYS2 command failed ($LASTEXITCODE): $Command" }
}
# Core updates may require a new login shell before the full update.
Invoke-UcrtShell 'pacman -Syu --noconfirm'
Invoke-UcrtShell 'pacman -Syu --noconfirm'
Invoke-UcrtShell 'pacman -S --needed --noconfirm mingw-w64-ucrt-x86_64-{gcc,rust,gtk4,json-c}'
Invoke-UcrtShell 'bash packaging/windows.sh'

$ErrorActionPreference = "Stop"
Write-Host "Instalando PSAI (PowerShell No-Code)..." -ForegroundColor Cyan

$dest = "$env:USERPROFILE\PSAI"
New-Item -ItemType Directory -Path $dest -Force | Out-Null

$url = "https://github.com/assumcaonerd/powershell-nocode/releases/latest/download/psai.exe"
Invoke-WebRequest -Uri $url -OutFile "$dest\psai.exe"

$userPath = [Environment]::GetEnvironmentVariable("Path", "User")
if ($userPath -notlike "*$dest*") {
    [Environment]::SetEnvironmentVariable("Path", "$userPath;$dest", "User")
}

Set-ExecutionPolicy -ExecutionPolicy RemoteSigned -Scope CurrentUser -Force
if (!(Test-Path $PROFILE)) {
    New-Item -ItemType File -Path $PROFILE -Force | Out-Null
}
$prof = Get-Content $PROFILE -Raw -ErrorAction SilentlyContinue
if ($prof -notmatch "psai") {
    Set-Content -Path $PROFILE -Value "chcp 65001 | Out-Null`npsai"
}

Write-Host "`nPSAI instalado com sucesso! Feche e abra o Windows PowerShell para usar." -ForegroundColor Green


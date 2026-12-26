Write-Host "Desinstalando PSAI..." -ForegroundColor Yellow

Stop-Process -Name psai -Force -ErrorAction SilentlyContinue

$dest = "$env:USERPROFILE\PSAI"
if (Test-Path $dest) { Remove-Item -Path $dest -Recurse -Force }

$chave = "$env:USERPROFILE\.psai_key"
if (Test-Path $chave) { Remove-Item -Path $chave -Force }

$userPath = [Environment]::GetEnvironmentVariable("Path", "User")
if ($userPath -like "*$dest*") {
    $novoPath = ($userPath -split ";" | Where-Object { $_ -ne $dest }) -join ";"
    [Environment]::SetEnvironmentVariable("Path", $novoPath, "User")
}

if (Test-Path $PROFILE) {
    $linhas = Get-Content $PROFILE | Where-Object { $_ -notmatch "psai" -and $_ -notmatch "chcp 65001" }
    Set-Content -Path $PROFILE -Value $linhas
}

Write-Host "PSAI removido com sucesso! Reinicie o Windows PowerShell." -ForegroundColor Green

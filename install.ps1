$InstallDir = "$HOME\bin"
New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null

Copy-Item ".\go-core.exe" "$InstallDir\go-core.exe" -Force
Copy-Item ".\go.ps1" "$InstallDir\go.ps1" -Force

$UserPath = [Environment]::GetEnvironmentVariable("Path", "User")
if ($UserPath -notlike "*$InstallDir*") {
    [Environment]::SetEnvironmentVariable("Path", "$UserPath;$InstallDir", "User")
}

if (!(Test-Path $PROFILE)) { New-Item -ItemType File -Path $PROFILE -Force | Out-Null }
$ProfileContent = Get-Content $PROFILE -Raw -ErrorAction SilentlyContinue
if ($ProfileContent -notlike "*go.ps1*") {
    Add-Content $PROFILE "`n. `"$InstallDir\go.ps1`""
}

Write-Host "Installed! Restart PowerShell and run: go add work ." -ForegroundColor Green

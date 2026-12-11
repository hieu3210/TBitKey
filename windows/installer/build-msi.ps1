# Builds the TBitKey MSI with WiX v5. Used by CI and the release workflow.
#   pwsh windows/installer/build-msi.ps1 -Version 0.1.1 -Arch x64 -Exe <path> -Out <path.msi>
# Failures are echoed as GitHub annotations so they are visible without the raw log.
param(
    [Parameter(Mandatory)] [string] $Version,
    [Parameter(Mandatory)] [ValidateSet('x64', 'arm64')] [string] $Arch,
    [Parameter(Mandatory)] [string] $Exe,
    [Parameter(Mandatory)] [string] $Out
)
$ErrorActionPreference = 'Stop'
# WiX 5 targets .NET 6; let it run on the newer runtime the runner has.
$env:DOTNET_ROLL_FORWARD = 'Major'

function Invoke-Logged([string] $what, [scriptblock] $cmd) {
    $output = & $cmd 2>&1 | Out-String
    Write-Host $output
    if ($LASTEXITCODE -ne 0) {
        $lines = $output -split "`r?`n" | Where-Object { $_.Trim() } | Select-Object -Last 9
        Write-Host "::error title=$what failed::exit code $LASTEXITCODE"
        foreach ($l in $lines) { Write-Host "::error title=$what::$($l.Trim())" }
        exit 1
    }
}

if (-not (Get-Command wix -ErrorAction SilentlyContinue)) {
    Invoke-Logged 'wix install' { dotnet tool install --global wix --version 5.0.2 }
    $env:PATH += ";$env:USERPROFILE\.dotnet\tools"
}
Invoke-Logged 'wix version' { wix --version }
Invoke-Logged 'wix extension' { wix extension add -g WixToolset.Util.wixext/5.0.2 }
New-Item -ItemType Directory -Force -Path (Split-Path $Out) | Out-Null
# MSI versions are numeric only: 1.0.0-rc.1 installs as 1.0.0.
$msiVersion = ($Version -split '-')[0]
Invoke-Logged 'wix build' {
    wix build "$PSScriptRoot\TBitKey.wxs" -arch $Arch -ext WixToolset.Util.wixext `
        -d "Version=$msiVersion" -d "ExePath=$Exe" -o $Out
}
Write-Host "Built $Out"

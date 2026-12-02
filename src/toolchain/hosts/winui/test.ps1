# The WinUI host's app and core under every .NET analyzer, warnings as errors [NATIVE-LINTS], then the core's
# suites with line coverage as Cobertura at the path given (scripts/coverage.mjs reads it). Run from PowerShell, never
# MSYS2: its runtime enables the backup privilege, which reads folders their ACLs deny, so the walk's
# unreadable-folder case would not run.
param([Parameter(Mandatory)][string]$Coverage)
$ErrorActionPreference = 'Stop'
New-Item -ItemType Directory -Force -Path (Split-Path $Coverage) | Out-Null
Push-Location $PSScriptRoot
try {
    # The app has no suite of its own, so its build is where every analyzer error in it fails CI.
    dotnet build OspreyHost -c Release --nologo
    if ($LASTEXITCODE -ne 0) { throw "the WinUI app's build failed ($LASTEXITCODE)" }
    dotnet test --project OspreyHost.Tests -- --coverage --coverage-output-format cobertura --coverage-output $Coverage
    if ($LASTEXITCODE -ne 0) { throw "dotnet test failed ($LASTEXITCODE)" }
} finally {
    Pop-Location
}

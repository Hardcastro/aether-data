$ErrorActionPreference = "Stop"
Push-Location $PSScriptRoot
try { cargo run --locked } finally { Pop-Location }

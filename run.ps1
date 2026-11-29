$env:Path = [Environment]::GetEnvironmentVariable('Path','User') + ';' + $env:Path

if ($args.Count -gt 0 -and $args[0] -eq 'check') {
    $cargo = Get-Command cargo -ErrorAction SilentlyContinue
    $gcc = Get-Command gcc -ErrorAction SilentlyContinue
    Write-Output ("cargo: " + $(if ($cargo) { $cargo.Source } else { "NOT FOUND" }))
    Write-Output ("gcc:   " + $(if ($gcc) { $gcc.Source } else { "NOT FOUND" }))
    exit 0
}

Set-Location $PSScriptRoot
cargo run --release

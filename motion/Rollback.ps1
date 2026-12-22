$ErrorActionPreference = 'Stop'
$pointer = Join-Path $PSScriptRoot 'current.txt'
$previous = "$pointer.previous"
$lock = [IO.File]::Open((Join-Path $PSScriptRoot 'update.lock'), 'OpenOrCreate', 'ReadWrite', 'None')
try {
    if (!(Test-Path $pointer)) { throw 'Already running the original package' }
    Set-Content (Join-Path $PSScriptRoot 'pause-updates') 'Remove this file to resume updates.'
    if (Test-Path $previous) {
        [IO.File]::Replace($previous, $pointer, "$pointer.failed")
    } else {
        Move-Item -LiteralPath $pointer -Destination "$pointer.failed" -Force
    }
} finally { $lock.Dispose() }

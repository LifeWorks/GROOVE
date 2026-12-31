# Drive only the Studio instance started by desktop_platform.py on its own hosted machine.
param([int]$StudioProcess, [string]$EventsFile, [string]$Python)
$ErrorActionPreference = 'Stop'
if ($env:GITHUB_ACTIONS -ne 'true' -or $env:RUNNER_OS -ne 'Windows') {
    throw 'Requires an isolated GitHub Windows runner'
}
$app = Get-Process -Id $StudioProcess
if ($app.ProcessName -ne 'groove-studio') { throw 'Expected the installed GROOVE Studio' }
$controller = Join-Path $PSScriptRoot 'windows_input.py'
$keys = @{
    'ctrl+i' = '^i'
    'alt+l' = '%l'
    'ctrl+a' = '^a'
    'enter' = '{ENTER}'
    'f4' = '{F4}'
    'alt+3' = '%3'
    'alt+s' = '%s'
    'f8' = '{F8}'
    'f9' = '{F9}'
    'alt+5' = '%5'
    'f7' = '{F7}'
    'esc' = '{ESC}'
}
function Send-StudioInput([string]$text) {
    $app.Refresh()
    if ($app.HasExited -or -not $app.MainWindowTitle.StartsWith('GROOVE Studio')) {
        throw 'The Studio window is unavailable'
    }
    & $Python -IB $controller $StudioProcess send $text
    if ($LASTEXITCODE) { throw "Input failed at $text" }
    Start-Sleep -Milliseconds 230
}
foreach ($line in Get-Content -LiteralPath $EventsFile) {
    $action, $item = $line -split ' ', 2
    Write-Output "$line  $($app.MainWindowTitle)"
    switch ($action) {
        'key' {
            if (-not $keys.ContainsKey($item)) { throw "Unknown key $item" }
            Send-StudioInput $keys[$item]
        }
        'type' {
            if ($item -notin 'workspace','existing','123') { throw 'Unexpected text' }
            Send-StudioInput $item
        }
        'wait' { Start-Sleep -Milliseconds ([int]$item) }
        'move' { } # Only used for X11 screenshot positioning.
        'shot' {
            & $Python -IB $controller $StudioProcess shot $item
            if ($LASTEXITCODE) { throw "Window capture failed at $item" }
            $app.Refresh()
            Write-Output "Window $item  $($app.MainWindowTitle)"
        }
        default {
            $deadline = [DateTime]::UtcNow.AddSeconds(12)
            do {
                $app.Refresh()
                if ($app.HasExited) { throw 'Studio closed early' }
                switch ($action) {
                    'expect' { $done = $app.MainWindowTitle.Contains($item) }
                    'file' { $done = Test-Path -LiteralPath $item -PathType Leaf }
                    'contains' {
                        $name, $fragment = $item -split ' ', 2
                        $done = (Test-Path -LiteralPath $name) -and
                            (Get-Content -LiteralPath $name -Raw).Contains($fragment)
                    }
                    default { throw "Unknown step $line" }
                }
                if ([DateTime]::UtcNow -ge $deadline) { throw "Timeout on $line  $($app.MainWindowTitle)" }
                Start-Sleep -Milliseconds 100
            } until ($done)
        }
    }
}

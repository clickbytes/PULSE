# Runs the real PULSE window on Windows and drives it through the control channel with the
# independent client: walkthrough, attack, one screenshot. Exits non-zero when the walkthrough or
# the attack has a FAIL, when the control port or the screenshot is missing, or when the window
# cannot be built or started. Works in PowerShell 7 and Windows PowerShell 5.1.
#   pwsh -File tools/windows_window.ps1
# Environment: OUT (default <checkout>\window-out), TARGET_DIR (default cargo's own target folder).
# The window is stopped by its process id: CloseMainWindow, then Stop-Process after 10 s. Its exit
# code goes to OUT\window-exit.txt (the K6 evidence).
$ErrorActionPreference = 'Stop'
$src = Split-Path -Parent $PSScriptRoot
Set-Location $src
$out = if ($env:OUT) { $env:OUT } else { Join-Path $src 'window-out' }
$tmpRoot = if ($env:RUNNER_TEMP) { $env:RUNNER_TEMP } else { [System.IO.Path]::GetTempPath() }
$work = Join-Path $tmpRoot ("pulse-window-" + [guid]::NewGuid().ToString('N').Substring(0, 8))
New-Item -ItemType Directory -Force -Path $out, (Join-Path $out 'shots'), $work | Out-Null
$out = (Resolve-Path $out).Path
$shots = Join-Path $out 'shots'
$status = 0
$win = $null

function Get-Count([string]$pattern, [string]$file) {
    if (-not (Test-Path $file)) { return 0 }
    return @(Select-String -Path $file -Pattern $pattern -CaseSensitive).Count
}

try {
    if ($env:TARGET_DIR) { $env:CARGO_TARGET_DIR = $env:TARGET_DIR }
    $targetDir = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { Join-Path $src 'target' }
    cargo build -q -p pulse-ui --release
    if ($LASTEXITCODE -ne 0) { throw "cargo build failed" }
    $exe = Join-Path $targetDir 'release\pulse-ui.exe'

    $repo = Join-Path $work 'half-life-3'
    git clone -q (Join-Path $src 'fixtures/real/half-life-3.bundle') $repo 2>$null
    git -C $repo checkout -q main
    if ($LASTEXITCODE -ne 0) { throw "cannot check out main in the fixture clone" }
    $ctl = Join-Path $work 'ctl'
    New-Item -ItemType Directory -Force -Path $ctl | Out-Null
    $token = Join-Path $ctl 'token'
    $port = Join-Path $ctl 'control.port'
    $shot = Join-Path $shots 'windows-c0013.png'
    Remove-Item -ErrorAction SilentlyContinue $shot

    $args = @($repo, '--size', '1440x900', '--control', '0', '--control-token-file', $token,
        '--control-write-root', $shots, '--state', (Join-Path $work 'state.json'))
    $win = Start-Process -FilePath $exe -ArgumentList $args -PassThru `
        -RedirectStandardError (Join-Path $out 'window-stderr.txt') `
        -RedirectStandardOutput (Join-Path $out 'window-stdout.txt')
    for ($i = 0; $i -lt 120; $i++) {
        if ((Test-Path $port) -and (Get-Item $port).Length -gt 0) { break }
        if ($win.HasExited) { break }
        Start-Sleep -Milliseconds 500
    }
    if (-not (Test-Path $port) -or (Get-Item $port).Length -eq 0) {
        throw "the window did not open its control port; see $out\window-stderr.txt"
    }
    $portNo = (Get-Content $port -Raw).Trim()
    Write-Host "window pid $($win.Id) port $portNo"

    $py = if (Get-Command py -ErrorAction SilentlyContinue) { @('py', '-3') } else { @('python') }
    function Invoke-Client([string]$outFile, [string[]]$clientArgs) {
        $all = @($py[1..($py.Count)] | Where-Object { $_ }) + @('-I', 'tools/control_client.py', '--port', $portNo, '--token-file', $token) + $clientArgs
        $o = & $py[0] @all 2>&1 | ForEach-Object { "$_" }
        $code = $LASTEXITCODE
        if ($outFile) { Set-Content -Path $outFile -Value $o -Encoding utf8 }
        return $code
    }
    $wt = Join-Path $out 'walkthrough.txt'
    $at = Join-Path $out 'attack.txt'
    if ((Invoke-Client $wt @('walkthrough', '--write-root', $shots)) -ne 0) { Write-Host 'walkthrough: client exit non-zero'; $status = 1 }
    if ((Invoke-Client $at @('attack')) -ne 0) { Write-Host 'attack: client exit non-zero'; $status = 1 }
    Invoke-Client $null @('command', '{"command":"select","arg":"C-0013"}') | Out-Null
    Start-Sleep -Seconds 1
    Invoke-Client (Join-Path $out 'screenshot.txt') @('screenshot', 'windows-c0013.png') | Out-Null
    $wf = Get-Count 'FAIL' $wt
    $af = Get-Count 'FAIL' $at
    Write-Host "walkthrough: $(Get-Count 'PASS' $wt) PASS, $wf FAIL"
    Write-Host "attack: $(Get-Count 'PASS' $at) PASS, $af FAIL"
    if ($wf -ne 0 -or $af -ne 0) { $status = 1 }
    if (-not (Test-Path $shot) -or (Get-Item $shot).Length -eq 0) {
        Write-Host "no screenshot was written to $shot"; $status = 1
    }
} catch {
    Write-Host "error: $_"
    $status = 1
} finally {
    if ($win) {
        $exit = 'still running'
        if (-not $win.HasExited) {
            [void]$win.CloseMainWindow()
            if (-not $win.WaitForExit(10000)) {
                Stop-Process -Id $win.Id -Force
                [void]$win.WaitForExit(5000)
                $how = 'stopped by Stop-Process after 10 s'
            } else { $how = 'closed by CloseMainWindow' }
        } else { $how = 'had already exited' }
        if ($win.HasExited) { $exit = $win.ExitCode }
        $line = "window pid $($win.Id): $how, exit code $exit"
        Write-Host $line
        Set-Content -Path (Join-Path $out 'window-exit.txt') -Value $line -Encoding utf8
    }
    Remove-Item -Recurse -Force -ErrorAction SilentlyContinue $work
}
if ($status -eq 0) { Write-Host 'window run: OK' } else { Write-Host 'window run: FAILED' }
exit $status

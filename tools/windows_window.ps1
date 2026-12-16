# Runs the real PULSE window on Windows and drives it through the control channel with the
# independent client: walkthrough, attack, one screenshot. Exits non-zero when the walkthrough or
# the attack has a FAIL, when the control port or the screenshot is missing, or when the window
# cannot be built or started, or when the window exits non-zero or has to be force-stopped.
# Works in PowerShell 7 and Windows PowerShell 5.1.
#   pwsh -File tools/windows_window.ps1
# Environment: OUT (default <checkout>\window-out), TARGET_DIR (default cargo's own target folder),
# PULSE_UI_FEATURES (wgpu: build with --features wgpu and run the window with PULSE_RENDERER=wgpu;
# empty: the default glow window; any other value stops the run).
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
    $featureArgs = @()
    if ($env:PULSE_UI_FEATURES -eq 'wgpu') {
        $featureArgs = @('--features', 'wgpu')
        if (-not $env:PULSE_RENDERER) { $env:PULSE_RENDERER = 'wgpu' }
    } elseif ($env:PULSE_UI_FEATURES) {
        throw "PULSE_UI_FEATURES must be wgpu or empty, not '$env:PULSE_UI_FEATURES'"
    }
    cargo build -q -p pulse-ui --release @featureArgs
    if ($LASTEXITCODE -ne 0) { throw "cargo build failed" }
    Write-Host "renderer: $(if ($env:PULSE_RENDERER) { $env:PULSE_RENDERER } else { 'glow (default)' })"
    $exe = Join-Path $targetDir 'release\pulse-ui.exe'

    $repo = Join-Path $work 'half-life-3'
    # git writes warnings to stderr; Windows PowerShell 5.1 turns those lines into errors under
    # 'Stop'. Run git with 'Continue' and judge the result by its exit code instead.
    $eap = $ErrorActionPreference
    $ErrorActionPreference = 'Continue'
    git clone -q (Join-Path $src 'fixtures/real/half-life-3.bundle') $repo 2>$null
    $cloneCode = $LASTEXITCODE
    git -C $repo checkout -q main 2>$null
    $checkoutCode = $LASTEXITCODE
    $ErrorActionPreference = $eap
    if ($cloneCode -ne 0) { throw "cannot clone the fixture bundle (git exit $cloneCode)" }
    if ($checkoutCode -ne 0) { throw "cannot check out main in the fixture clone" }
    $ctl = Join-Path $work 'ctl'
    New-Item -ItemType Directory -Force -Path $ctl | Out-Null
    $token = Join-Path $ctl 'token'
    $port = Join-Path $ctl 'control.port'
    $shot = Join-Path $shots 'windows-c0013.png'
    Remove-Item -ErrorAction SilentlyContinue $shot

    # Start-Process joins an array with spaces and adds no quotes, so each argument is quoted here
    # (a path with a space stays one argument; a Windows path cannot contain a double quote).
    $winArgs = @($repo, '--size', '1440x900', '--control', '0', '--control-token-file', $token,
        '--control-write-root', $shots, '--state', (Join-Path $work 'state.json')) |
        ForEach-Object { '"' + $_ + '"' }
    $win = Start-Process -FilePath $exe -ArgumentList $winArgs -PassThru `
        -RedirectStandardError (Join-Path $out 'window-stderr.txt') `
        -RedirectStandardOutput (Join-Path $out 'window-stdout.txt')
    # Windows PowerShell 5.1 gives no ExitCode for a redirected process unless its handle is cached now.
    $null = $win.Handle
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
        $all = @($py | Select-Object -Skip 1) + @('-I', 'tools/control_client.py', '--port', $portNo, '--token-file', $token) + $clientArgs
        $eap = $ErrorActionPreference
        $ErrorActionPreference = 'Continue'
        $o = & $py[0] @all 2>&1 | ForEach-Object { "$_" }
        $code = $LASTEXITCODE
        $ErrorActionPreference = $eap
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
        if ($win.HasExited) {
            # The window must stay up until this script stops it; an earlier exit fails the run.
            $how = 'had already exited'; $status = 1
        } else {
            [void]$win.CloseMainWindow()
            if ($win.WaitForExit(10000)) {
                $how = 'closed by CloseMainWindow'
            } else {
                # Already gone is fine: the window can exit in the gap after WaitForExit.
                Stop-Process -Id $win.Id -Force -ErrorAction SilentlyContinue
                [void]$win.WaitForExit(5000)
                $how = 'stopped by Stop-Process after 10 s'; $status = 1
            }
        }
        if ($win.HasExited) { $exit = $win.ExitCode }
        # A non-zero exit code (or no exit at all) fails the run: this is the K6 evidence.
        if ($exit -ne 0) { $status = 1 }
        $line = "window pid $($win.Id): $how, exit code $exit"
        Write-Host $line
        Set-Content -Path (Join-Path $out 'window-exit.txt') -Value $line -Encoding utf8
    }
    Remove-Item -Recurse -Force -ErrorAction SilentlyContinue $work
}
if ($status -eq 0) { Write-Host 'window run: OK' } else { Write-Host 'window run: FAILED' }
exit $status

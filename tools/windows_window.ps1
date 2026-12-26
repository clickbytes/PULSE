# Runs the real PULSE window on Windows and drives it through the control channel with the
# independent client: walkthrough, attack, one screenshot. Then a second window with the new frame
# (PULSE_NEW_FRAME=1): open a record page, check `state`, one screenshot. Exits non-zero when the
# walkthrough or the attack has a FAIL, when a step of the second window fails, when the control
# port or the screenshot is missing, or when a window cannot be built or started, or when it exits
# non-zero or has to be force-stopped.
# Works in PowerShell 7 and Windows PowerShell 5.1.
#   pwsh -File tools/windows_window.ps1
# Environment: OUT (default <checkout>\window-out), TARGET_DIR (default cargo's own target folder),
# PULSE_UI_FEATURES (wgpu: build with --features wgpu and run the window with PULSE_RENDERER=wgpu;
# empty: the default glow window; any other value stops the run),
# PULSE_WINDOW_OFFSCREEN (1: the window opens outside every screen, without focus or a taskbar
# button, so a run on a person's desktop never shows a window or takes their keys; 0: a normal
# window. Default: 1, except in CI, where GitHub sets CI=true and the default stays 0).
# The window is stopped by its process id: WM_CLOSE to its drawn window, then Stop-Process after 10 s. Its exit
# code goes to OUT\window-exit.txt (the K6 evidence); the second window's to OUT\frame-window-exit.txt.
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

# Evidence that the person's desktop was left alone: every visible top-level window of the
# process lies outside the virtual screen, and none of them is the foreground window.
# Checked again after the walkthrough.
function Test-Offscreen([string]$when) {
    $vx = [PulseCheck.User32]::GetSystemMetrics(76); $vy = [PulseCheck.User32]::GetSystemMetrics(77)
    $vw = [PulseCheck.User32]::GetSystemMetrics(78); $vh = [PulseCheck.User32]::GetSystemMetrics(79)
    $shown = [PulseCheck.User32]::VisibleOf([uint32]$win.Id, $true)
    $hidden = [PulseCheck.User32]::VisibleOf([uint32]$win.Id, $false).Count
    if ($shown.Count -eq 0) { throw "off-screen check ($when): the process has no visible window" }
    $rects = @(); $overlaps = $false; $activatable = $false
    foreach ($h in $shown) {
        $r = New-Object PulseCheck.User32+RECT
        $null = [PulseCheck.User32]::GetWindowRect($h, [ref]$r)
        $rects += "$($r.Left),$($r.Top),$($r.Right),$($r.Bottom)"
        if ($r.Right -gt $vx -and $r.Left -lt ($vx + $vw) -and $r.Bottom -gt $vy -and $r.Top -lt ($vy + $vh)) { $overlaps = $true }
        # WS_EX_NOACTIVATE and WS_EX_TOOLWINDOW (ui/src/main.rs keep_out_of_focus): Windows
        # never activates the window, and Alt+Tab does not list it.
        $ex = [PulseCheck.User32]::GetWindowLong($h, -20)
        if (($ex -band 0x08000000) -eq 0 -or ($ex -band 0x80) -eq 0) { $activatable = $true }
    }
    $front = [PulseCheck.User32]::OwnerOf([PulseCheck.User32]::GetForegroundWindow()) -eq [uint32]$win.Id
    Write-Host "off-screen check ($when): $($shown.Count) drawn window(s), rect $($rects -join ' '); $hidden never drawn (layered, click-through); screens $vx,$vy ${vw}x$vh; foreground $front; no-activate $(-not $activatable)"
    if ($overlaps -or $front -or $activatable) { throw "off-screen check ($when): a window of the process is visible on a screen, has the focus or can be activated" }
}

# Starts a window on the fixture clone and waits for its control port. Sets $win, $token and
# $portNo for the script; $prefix names the window's own files in $out.
function Start-PulseWindow([string]$prefix, [string]$ctl, [string]$stateFile) {
    $script:prefix = $prefix
    New-Item -ItemType Directory -Force -Path $ctl | Out-Null
    $script:token = Join-Path $ctl 'token'
    $port = Join-Path $ctl 'control.port'
    # Start-Process joins an array with spaces and adds no quotes, so each argument is quoted here
    # (a path with a space stays one argument; a Windows path cannot contain a double quote).
    $winArgs = @($repo, '--size', '1440x900', '--control', '0', '--control-token-file', $token,
        '--control-write-root', $shots, '--state', $stateFile) |
        ForEach-Object { '"' + $_ + '"' }
    # -NoNewWindow: the debug window is a console program, and without it Start-Process opens a
    # visible console window for it on the desktop (and CloseMainWindow could pick that console).
    $script:win = Start-Process -FilePath $exe -ArgumentList $winArgs -PassThru -NoNewWindow `
        -RedirectStandardError (Join-Path $out "${prefix}window-stderr.txt") `
        -RedirectStandardOutput (Join-Path $out "${prefix}window-stdout.txt")
    # Windows PowerShell 5.1 gives no ExitCode for a redirected process unless its handle is cached now.
    $null = $win.Handle
    for ($i = 0; $i -lt 120; $i++) {
        if ((Test-Path $port) -and (Get-Item $port).Length -gt 0) { break }
        if ($win.HasExited) { break }
        Start-Sleep -Milliseconds 500
    }
    if (-not (Test-Path $port) -or (Get-Item $port).Length -eq 0) {
        throw "the window did not open its control port; see $out\${prefix}window-stderr.txt"
    }
    $script:portNo = (Get-Content $port -Raw).Trim()
    Write-Host "window pid $($win.Id) port $portNo"
    if ($env:PULSE_WINDOW_OFFSCREEN -eq '1') {
        # The control port opens before the window exists (ui/src/main.rs), and on a busy computer the
        # first frame can take seconds: wait for a drawn window before the first check.
        for ($i = 0; $i -lt 120; $i++) {
            if ($win.HasExited -or [PulseCheck.User32]::VisibleOf([uint32]$win.Id, $true).Count -gt 0) { break }
            Start-Sleep -Milliseconds 500
        }
        Test-Offscreen "${prefix}start"
    }
}

# Closes the window this script started, by its own handle and process id.
function Stop-PulseWindow {
    $exit = 'still running'
    if ($win.HasExited) {
        # The window must stay up until this script stops it; an earlier exit fails the run.
        $how = 'had already exited'; $script:status = 1
    } else {
        # WM_CLOSE goes to the window that is drawn. CloseMainWindow picks the first visible window
        # with no owner, which can be winit's never-drawn helper window instead.
        $drawn = [PulseCheck.User32]::VisibleOf([uint32]$win.Id, $true)
        if ($drawn.Count -gt 0) {
            foreach ($h in $drawn) { [void][PulseCheck.User32]::PostMessage($h, 0x0010, [IntPtr]::Zero, [IntPtr]::Zero) }
            $asked = 'WM_CLOSE to its window'
        } else {
            [void]$win.CloseMainWindow(); $asked = 'CloseMainWindow'
        }
        if ($win.WaitForExit(10000)) {
            $how = "closed by $asked"
        } else {
            # Already gone is fine: the window can exit in the gap after WaitForExit.
            Stop-Process -Id $win.Id -Force -ErrorAction SilentlyContinue
            [void]$win.WaitForExit(5000)
            $how = 'stopped by Stop-Process after 10 s'; $script:status = 1
        }
    }
    if ($win.HasExited) { $exit = $win.ExitCode }
    # A non-zero exit code (or no exit at all) fails the run: this is the K6 evidence.
    if ($exit -ne 0) { $script:status = 1 }
    $line = "window pid $($win.Id): $how, exit code $exit"
    Write-Host $line
    Set-Content -Path (Join-Path $out "$($script:prefix)window-exit.txt") -Value $line -Encoding utf8
    # Kept while it still runs, so that the end of the script tries again.
    if ($win.HasExited) { $script:win = $null }
}

# One step against the second window; a non-zero exit of the client ends the run.
function Invoke-FrameStep([string]$step, [string]$outFile, [string[]]$clientArgs) {
    if ((Invoke-Client $outFile $clientArgs) -ne 0) { throw "frame step '$step': client exit non-zero; see $outFile" }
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
    if ($null -eq $env:PULSE_WINDOW_OFFSCREEN) {
        $env:PULSE_WINDOW_OFFSCREEN = if ($env:CI -eq 'true') { '0' } else { '1' }
    }
    Write-Host "window: $(if ($env:PULSE_WINDOW_OFFSCREEN -eq '1') { 'off-screen, no focus' } else { 'on screen' })"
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
    $shot = Join-Path $shots 'windows-c0013.png'
    Remove-Item -ErrorAction SilentlyContinue $shot

    # The windows of the process: for the off-screen check and to close the PULSE window itself.
    Add-Type -Namespace PulseCheck -Name User32 -MemberDefinition @'
[DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out RECT r);
[DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
[DllImport("user32.dll")] public static extern int GetSystemMetrics(int i);
[DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
[DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);
public delegate bool EnumProc(IntPtr h, IntPtr l);
[DllImport("user32.dll")] public static extern bool EnumWindows(EnumProc f, IntPtr l);
[DllImport("user32.dll")] public static extern bool PostMessage(IntPtr h, uint m, IntPtr w, IntPtr l);
public struct RECT { public int Left, Top, Right, Bottom; }
[DllImport("user32.dll")] public static extern int GetWindowLong(IntPtr h, int i);
[DllImport("user32.dll")] public static extern bool GetLayeredWindowAttributes(IntPtr h, out uint key, out byte alpha, out uint flags);
public static uint OwnerOf(IntPtr h) { uint p; GetWindowThreadProcessId(h, out p); return p; }
// A layered, click-through window whose layer was never set is not drawn at all. winit keeps such
// a window ("Winit Thread Event Target") visible only to receive messages.
public static bool NeverDrawn(IntPtr h) {
    int ex = GetWindowLong(h, -20);
    uint key, flags; byte alpha;
    return (ex & 0x80000) != 0 && (ex & 0x20) != 0 && !GetLayeredWindowAttributes(h, out key, out alpha, out flags);
}
public static System.Collections.Generic.List<IntPtr> VisibleOf(uint pid, bool drawn) {
    var list = new System.Collections.Generic.List<IntPtr>();
    EnumWindows(delegate (IntPtr h, IntPtr l) {
        if (OwnerOf(h) == pid && IsWindowVisible(h) && NeverDrawn(h) != drawn) { list.Add(h); }
        return true;
    }, IntPtr.Zero);
    return list;
}
'@
    Start-PulseWindow '' (Join-Path $work 'ctl') (Join-Path $work 'state.json')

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
    if ($env:PULSE_WINDOW_OFFSCREEN -eq '1' -and -not $win.HasExited) { Test-Offscreen 'end' }
    $wf = Get-Count 'FAIL' $wt
    $af = Get-Count 'FAIL' $at
    Write-Host "walkthrough: $(Get-Count 'PASS' $wt) PASS, $wf FAIL"
    Write-Host "attack: $(Get-Count 'PASS' $at) PASS, $af FAIL"
    if ($wf -ne 0 -or $af -ne 0) { $status = 1 }
    if (-not (Test-Path $shot) -or (Get-Item $shot).Length -eq 0) {
        Write-Host "no screenshot was written to $shot"; $status = 1
    }

    # The second run: the new frame, in a window of its own with a fresh state and token folder.
    Stop-PulseWindow
    if ($win) { throw "frame step 'start': the first window did not exit" }
    $frameShot = Join-Path $shots 'windows-frame-c0013.png'
    Remove-Item -ErrorAction SilentlyContinue $frameShot
    $priorFrame = $env:PULSE_NEW_FRAME
    $env:PULSE_NEW_FRAME = '1'
    try {
        Start-PulseWindow 'frame-' (Join-Path $work 'ctl-frame') (Join-Path $work 'state-frame.json')
    } finally {
        $env:PULSE_NEW_FRAME = $priorFrame
    }
    $openOut = Join-Path $out 'frame-open.txt'
    Invoke-FrameStep 'open' $openOut @('open', '--record', 'C-0013')
    if ((Get-Count 'FAIL' $openOut) -ne 0) { throw "frame step 'open': FAIL; see $openOut" }
    # `state` only reads, so it is repeated while it answers `busy` (docs/CONTROL-CHANNEL.md).
    $stateOut = Join-Path $out 'frame-state.txt'
    for ($i = 0; $i -lt 12; $i++) {
        $code = Invoke-Client $stateOut @('state')
        if ($code -eq 0 -or (Get-Count '"error": "busy"' $stateOut) -eq 0) { break }
        Start-Sleep -Seconds 1
    }
    if ($code -ne 0) { throw "frame step 'state': client exit non-zero; see $stateOut" }
    # No FAIL count here: the answer holds record text of the lab.
    $active = (Get-Content $stateOut -Raw -Encoding utf8 | ConvertFrom-Json).result.window.active.record
    if ($active -cne 'C-0013') { throw "frame step 'state': window.active is '$active', not C-0013; see $stateOut" }
    Start-Sleep -Seconds 1
    $shotOut = Join-Path $out 'frame-screenshot.txt'
    Invoke-FrameStep 'screenshot' $shotOut @('screenshot', 'windows-frame-c0013.png')
    if ((Get-Count 'FAIL' $shotOut) -ne 0) { throw "frame step 'screenshot': FAIL; see $shotOut" }
    if (-not (Test-Path $frameShot) -or (Get-Item $frameShot).Length -eq 0) {
        throw "frame step 'screenshot': no picture was written to $frameShot"
    }
    if ($env:PULSE_WINDOW_OFFSCREEN -eq '1' -and -not $win.HasExited) { Test-Offscreen 'frame-end' }
    Write-Host "new frame: record page C-0013 opened, picture $frameShot"
} catch {
    Write-Host "error: $_"
    $status = 1
} finally {
    if ($win) { Stop-PulseWindow }
    Remove-Item -Recurse -Force -ErrorAction SilentlyContinue $work
}
if ($status -eq 0) { Write-Host 'window run: OK' } else { Write-Host 'window run: FAILED' }
exit $status

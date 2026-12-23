# Opens a real window on Windows, saves a picture of the screen, and checks
# that something is drawn and that it closes.
#
#     cargo build -p counter; ci/window.ps1 out.png
param([string]$Out = "window.png")
$ErrorActionPreference = "Stop"
$log = "$Out.log"
$app = Start-Process target/debug/counter.exe -PassThru -RedirectStandardError $log
$null = $app.Handle # or the exit code is lost
for ($i = 0; $i -lt 40 -and -not $app.HasExited; $i++) {
    Start-Sleep -Milliseconds 500
    $app.Refresh()
    if ($app.MainWindowHandle -ne 0) { break }
}
if ($app.HasExited) { Get-Content $log; throw "the app ended by itself: $($app.ExitCode)" }
if ($app.MainWindowHandle -eq 0) { throw "no window" }
Start-Sleep 5

Add-Type -AssemblyName System.Drawing
Add-Type @"
using System; using System.Runtime.InteropServices;
public struct Rect { public int L, T, R, B; }
public static class Win {
    [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr w);
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr w, out Rect r);
}
"@
[Win]::SetProcessDPIAware() | Out-Null
[Win]::SetForegroundWindow($app.MainWindowHandle) | Out-Null
Start-Sleep 1
$r = New-Object Rect
[Win]::GetWindowRect($app.MainWindowHandle, [ref]$r) | Out-Null
$size = New-Object System.Drawing.Size ($r.R - $r.L), ($r.B - $r.T)
$picture = New-Object System.Drawing.Bitmap $size.Width, $size.Height
$g = [System.Drawing.Graphics]::FromImage($picture)
$g.CopyFromScreen($r.L, $r.T, 0, 0, $size)
$picture.Save((Join-Path (Get-Location) $Out))

# Below the title bar: a window that isn't drawn is one color.
$colors = @{}
for ($x = 20; $x -lt $size.Width - 20; $x += 3) {
    for ($y = 60; $y -lt $size.Height - 20; $y += 3) { $colors[$picture.GetPixel($x, $y).ToArgb()] = 1 }
}
Get-Content $log
if ($colors.Count -le 20) { throw "nothing is drawn ($($colors.Count) colors)" }

$app.CloseMainWindow() | Out-Null
if (-not $app.WaitForExit(10000)) { $app.Kill(); throw "it doesn't close" }
if ($app.ExitCode -ne 0) { throw "it ended with an error: $($app.ExitCode)" }
"window test, Windows: ok, $($colors.Count) colors"

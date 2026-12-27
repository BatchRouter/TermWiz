# Windows 11 check against the actual corner preference that DesignWiz sets in DWM.
param([Parameter(Mandatory)][string]$Program)
$ErrorActionPreference = 'Stop'
if ([Environment]::OSVersion.Version.Build -lt 22000) {
    throw 'Windows 11 or later is required for the DWM corner preference.'
}
if (-not ('TermWizFrame' -as [type])) {
    Add-Type @'
using System;
using System.Runtime.InteropServices;
public static class TermWizFrame {
    [DllImport("dwmapi.dll")]
    public static extern int DwmGetWindowAttribute(IntPtr window, int attribute, out uint value, int bytes);
}
'@
}
$old = $env:LOCALAPPDATA
$dir = Join-Path ([IO.Path]::GetTempPath()) ("termwiz-frame-" + [guid]::NewGuid())
$null = New-Item -ItemType Directory -Path "$dir\ShellWiz","$dir\TermWiz"
$look = "$dir\ShellWiz\look.txt"
try {
    $env:LOCALAPPDATA = $dir
    @{confirm=$false;default='Frame check';custom=@(@{name='Frame check';exe="$env:SystemRoot\System32\cmd.exe";args=@('/D','/Q')})} |
        ConvertTo-Json -Depth 6 |
        Set-Content "$dir\TermWiz\settings.json" -Encoding utf8NoBOM
    $app = Start-Process -FilePath (Resolve-Path $Program).Path -WindowStyle Hidden -PassThru
    foreach ($case in @(@('round',2),@('square',1),@('small',3),@('round',2))) {
        "corners $($case[0])" | Set-Content $look -Encoding ascii
        $ready = $false
        for ($i=0; $i -lt 80; $i++) {
            Start-Sleep -Milliseconds 125
            $app.Refresh()
            if ($app.HasExited) { throw 'TermWiz closed during the test.' }
            if ($app.MainWindowHandle -eq 0) { continue }
            [uint32]$actual = 0
            $hr = [TermWizFrame]::DwmGetWindowAttribute($app.MainWindowHandle,33,[ref]$actual,4)
            if ($hr -eq 0 -and $actual -eq $case[1]) { $ready=$true;break }
        }
        if (!$ready) { throw "Expected $($case[0]) corners, got $actual (HRESULT $hr)" }
        "DWM verified $($case[0]) corners"
    }
} finally {
    $env:LOCALAPPDATA = $old
    if ($app -and !$app.HasExited) {
        [void]$app.CloseMainWindow()
        if (!$app.WaitForExit(3000)) { $app.Kill($true) }
    }
}

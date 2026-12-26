# Run the packaged window with a disposable profile. No user settings are touched.
param([Parameter(Mandatory)][string]$Program, [string]$Distribution, [switch]$Extended)
$ErrorActionPreference = 'Stop'
$programPath = (Resolve-Path -LiteralPath $Program).Path
$local = $env:LOCALAPPDATA
$dir = Join-Path ([IO.Path]::GetTempPath()) ("termwiz-test-" + [guid]::NewGuid())
$profileDir = New-Item -ItemType Directory -Path (Join-Path $dir 'TermWiz')
try {
  $env:LOCALAPPDATA = $dir
  $shells = @(
    @{name='cmd';exe="$env:SystemRoot\System32\cmd.exe";args=@('/D','/Q','/C','echo 42 >result.txt')},
    @{name='PowerShell';exe="$env:SystemRoot\System32\WindowsPowerShell\v1.0\powershell.exe";args=@('-NoLogo','-NoProfile','-NonInteractive','-Command','Set-Content result.txt (20+22)')}
  )
  if ($Distribution) {
    $shells += @{name='WSL';exe="$env:SystemRoot\System32\wsl.exe";args=@('-d',$Distribution,'--exec','/bin/sh','-c','echo 42 > result.txt')}
  }
  if ($Extended) {
    $gitBash = Join-Path $env:ProgramFiles 'Git\bin\bash.exe'
    if (Test-Path -LiteralPath $gitBash) {
      $shells += @{name='GitBash';exe=$gitBash;args=@('--noprofile','--norc','-c','echo $((6*7)) > result.txt')}
    }
    $pwsh = Join-Path $PSHOME 'pwsh.exe'
    if (Test-Path -LiteralPath $pwsh) {
      $shells += @{name='PowerShell7';exe=$pwsh;args=@('-NoLogo','-NoProfile','-NonInteractive','-Command','Set-Content result.txt (6*7)')}
    }
  }
  foreach ($profile in $shells) {
    $cwd = New-Item -ItemType Directory -Path (Join-Path $dir $profile.name)
    $profile.cwd = $cwd.FullName
    $profile.name = "Smoke $($profile.name)"
    @{default=$profile.name;custom=@($profile);exit_close=$true;confirm=$false} |
      ConvertTo-Json -Depth 6 | Set-Content -LiteralPath (Join-Path $profileDir.FullName 'settings.json') -Encoding utf8NoBOM
    $p = Start-Process -FilePath $programPath -PassThru -WindowStyle Hidden
    if (!$p.WaitForExit(45000)) {
      if (!$p.HasExited) { $p.Kill() }
      throw "Window did not close for $($profile.name)"
    }
    $result = Get-Content -LiteralPath (Join-Path $cwd.FullName 'result.txt') -Raw
    if ($p.ExitCode -ne 0 -or $result.Trim() -ne '42') { throw "Failed $($profile.name)" }
    Write-Output "$($profile.name) passed"
  }
} finally {
  $env:LOCALAPPDATA = $local
}

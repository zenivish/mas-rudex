$ErrorActionPreference = 'Stop'
$compiler = Join-Path $env:LOCALAPPDATA 'tauri\NSIS-3.13\makensis.exe'
$hook = Join-Path $PSScriptRoot '..\src-tauri\windows-hooks.nsh'
$folder = New-Item -ItemType Directory -Path (Join-Path $env:TEMP ("rudex-test-" + [guid]::NewGuid()))
$test = Join-Path $folder.FullName 'test.nsi'
$runner = Join-Path $folder.FullName 'test.exe'
$file = Join-Path $folder.FullName 'fixture.exe'
try {
    @'
Unicode true
RequestExecutionLevel user
SilentInstall silent
OutFile "test.exe"
!include "Win\RestartManager.nsh"
!include "windows-hooks.nsh"
!define MAINBINARYNAME "fixture"
Var PassiveMode
Section
  StrCmp $EXEFILE "fixture.exe" 0 +3
  Sleep 3000
  Quit
  StrCpy $PassiveMode 0
  StrCpy $INSTDIR "$EXEDIR"
  !insertmacro NSIS_HOOK_PREUNINSTALL
  ; Follow the hook with Tauri's file lookup. Never call RmShutdown in a test.
  !insertmacro RestartManager_StartSession $4
  StrCmp $4 "" failed
  !insertmacro RestartManager_RegisterFile $4 "$INSTDIR\fixture.exe"
  StrCmp $0 0 0 done
  System::Call 'RSTRTMGR::RmGetList(p r4, *i .r1, *i .r2, p 0, *i .r3) i .r0'
  StrCmp $0 234 failed done
  failed:
    SetErrorLevel 9
  done:
    !insertmacro RestartManager_EndSession $4
SectionEnd
'@ | Set-Content -LiteralPath $test -Encoding ascii
    Copy-Item -LiteralPath $hook -Destination $folder.FullName
    & $compiler /V2 $test
    if ($LASTEXITCODE) { throw 'Kompilasi NSIS gagal' }

    foreach ($mode in 'missing', 'free', 'locked', 'shared', 'running') {
        $handle = $null
        $app = $null
        $blocked = $mode -in 'locked','running'
        if ($mode -ne 'missing') { [IO.File]::WriteAllText($file, 'fixture') }
        if ($mode -eq 'locked') { $handle = [IO.File]::OpenRead($file) }
        if ($mode -eq 'shared') { $handle = [IO.File]::Open($file, 'Open', 'Read', 'Read, Delete') }
        if ($mode -eq 'running') {
            Copy-Item -LiteralPath $runner -Destination $file -Force
            $app = Start-Process -FilePath $file -WindowStyle Hidden -PassThru
        }
        try {
            $p = Start-Process -FilePath $runner -WindowStyle Hidden -Wait -PassThru
            if ($app -and $app.HasExited) { throw 'Aplikasi simulasi berhenti terlalu dini' }
        } finally {
            if ($app) { $app.WaitForExit() }
            if ($handle) { $handle.Dispose() }
        }
        $expected = if ($blocked) { 2 } else { 0 }
        $exists = Test-Path -LiteralPath $file
        if ($p.ExitCode -ne $expected -or $exists -ne $blocked) {
            throw "$mode exit=$($p.ExitCode) file=$exists"
        }
        Write-Output "$mode OK"
    }
} finally {
    foreach ($name in 'fixture.exe','test.exe','test.nsi','windows-hooks.nsh') {
        $item = Join-Path $folder.FullName $name
        if (Test-Path -LiteralPath $item) { Remove-Item -LiteralPath $item }
    }
    [IO.Directory]::Delete($folder.FullName)
}

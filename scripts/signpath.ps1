param(
    [Parameter(Mandatory)]
    [ValidateSet('Prepare','Preview','Pack','Verify')]
    [string]$Stage
)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$version = (Get-Content "$root/src-tauri/tauri.conf.json" -Raw | ConvertFrom-Json).version
if ($version -notmatch '^[0-9]+\.[0-9]+\.[0-9]+$') { throw 'Gunakan versi stabil.' }
$release = Join-Path $root 'src-tauri\target\release'
$nsis = Join-Path $release 'nsis\x64'
$work = Join-Path $release 'signpath'
$setup = "Mas-Rudex-$version-Setup.exe"

function Assert-Binary($path, [bool]$signed) {
    $info = (Get-Item -LiteralPath $path).VersionInfo
    if ($info.ProductName -cne 'Mas Rudex' -or $info.ProductVersion -cne $version -or $info.FileVersion -cne $version) {
        throw "Metadata tidak cocok dengan Mas Rudex $version pada $path"
    }
    $sig = Get-AuthenticodeSignature -LiteralPath $path
    if ($signed) {
        if ($sig.Status -ne 'Valid' -or !$sig.TimeStamperCertificate -or
            $sig.SignerCertificate.GetNameInfo('SimpleName', $false) -cne 'SignPath Foundation') {
            throw "Tanda tangan, penerbit atau timestamp tidak valid pada $path"
        }
    } elseif ($sig.Status -ne 'NotSigned') {
        throw "Input untuk penandatanganan harus unsigned pada $path"
    }
}

if ($Stage -eq 'Verify') {
    $path = Join-Path $work "signed-setup\$setup"
    Assert-Binary $path $true
    $hash = (Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash.ToLowerInvariant()
    "$hash  $setup" | Set-Content -LiteralPath "$path.sha256" -Encoding ascii
    return
}

# NSIS creates its uninstaller while compiling. Capture it first, then embed
# the approved copy through the same NSIS hook used by local SignTool builds.
$script = Get-Content "$nsis\installer.nsi" -Raw
$marker = '!define UNINSTALLERSIGNCOMMAND ""'
if (!$script.Contains($marker) -or !$script.Contains('!insertmacro NSIS_HOOK_PREUNINSTALL') -or
    !$script.Contains('windows-hooks.nsh') -or !$script.Contains('!define OUTFILE "nsis-output.exe"')) {
    throw 'Periksa kembali template atau hook NSIS yang dihasilkan Tauri.'
}
if ($Stage -eq 'Prepare') {
    New-Item -ItemType Directory -Force "$work\unsigned" | Out-Null
    Assert-Binary "$release\mas-rudex.exe" $false
    Copy-Item "$release\mas-rudex.exe" "$work\unsigned\mas-rudex.exe"
    $command = 'copy /Y "%1" "' + $work + '\unsigned\uninstall.exe"'
} else {
    $signed = $Stage -eq 'Pack'
    $inputDir = if ($signed) { "$work\signed" } else { "$work\unsigned" }
    Assert-Binary "$inputDir\mas-rudex.exe" $signed
    Assert-Binary "$inputDir\uninstall.exe" $signed
    $main = '!define MAINBINARYSRCPATH "' + $release + '\mas-rudex.exe"'
    if (!$script.Contains($main) -or !$script.Contains('File "${MAINBINARYSRCPATH}"')) {
        throw 'Lokasi aplikasi di template NSIS berubah.'
    }
    $script = $script.Replace($main, '!define MAINBINARYSRCPATH "' + $inputDir + '\mas-rudex.exe"')
    $command = 'copy /Y "' + $inputDir + '\uninstall.exe" "%1"'
}
$hook = "!uninstfinalize '$command' = 0"
$script.Replace($marker, "$marker`n$hook") | Set-Content "$nsis\signpath.nsi" -Encoding utf8BOM
& "$env:LOCALAPPDATA\tauri\NSIS-3.13\makensis.exe" /V2 "$nsis\signpath.nsi"
if ($LASTEXITCODE) { throw 'Kompilasi NSIS gagal.' }
if ($Stage -eq 'Prepare') {
    Assert-Binary "$work\unsigned\uninstall.exe" $false
} else {
    Assert-Binary "$nsis\nsis-output.exe" $false
    $destination = if ($signed) { 'setup' } else { 'preview' }
    New-Item -ItemType Directory -Force "$work\$destination" | Out-Null
    Copy-Item "$nsis\nsis-output.exe" "$work\$destination\$setup"
}

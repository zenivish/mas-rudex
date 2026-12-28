$ErrorActionPreference = 'Stop'
function Assert-ReleaseSignature($path) {
    $sig = Get-AuthenticodeSignature -LiteralPath $path
    if ($sig.Status -ne 'Valid' -or !$sig.TimeStamperCertificate -or
        $sig.SignerCertificate.Thumbprint -ne $thumbprint) {
        throw "Tanda tangan, penerbit atau timestamp tidak valid: $path"
    }
}

$thumbprint = $env:MAS_RUDEX_SIGNING_THUMBPRINT
if ($thumbprint -notmatch '^[0-9A-Fa-f]{40}$') {
    throw 'Isi MAS_RUDEX_SIGNING_THUMBPRINT dengan thumbprint sertifikat code signing Windows.'
}
$cert = Get-ChildItem Cert:\CurrentUser\My -CodeSigningCert |
    Where-Object { $_.Thumbprint -eq $thumbprint }
if (!$cert -or !$cert.HasPrivateKey -or $cert.Subject -eq $cert.Issuer -or !$cert.Verify()) {
    throw 'Sertifikat tidak tersedia, tidak tepercaya, kedaluwarsa atau tidak memiliki kunci privat.'
}

$root = Split-Path -Parent $PSScriptRoot
Set-Location -LiteralPath $root
$version = (Get-Content src-tauri/tauri.conf.json -Raw | ConvertFrom-Json).version
if ($version -notmatch '^\d+\.\d+\.\d+$') { throw 'Gunakan nomor versi rilis stabil.' }
$env:CARGO_TARGET_DIR = Join-Path $root 'src-tauri\target'
$release = Join-Path $env:CARGO_TARGET_DIR 'release'
$setup = Join-Path $release "bundle\nsis\Mas Rudex_${version}_x64-setup.exe"
$output = Join-Path $root "outputs\Mas-Rudex-$version-Setup.exe"
if (Test-Path -LiteralPath $output) { throw "Paket sudah ada: $output" }

# Tauri passes these settings to SignTool for the app, NSIS uninstaller and setup.
$config = Join-Path $env:TEMP ("mas-rudex-" + [guid]::NewGuid() + ".json")
try {
    @{ bundle = @{ windows = @{
        certificateThumbprint = $thumbprint
        digestAlgorithm = 'sha256'
        timestampUrl = 'http://timestamp.digicert.com'
        tsp = $true
    } } } | ConvertTo-Json -Depth 4 | Set-Content -LiteralPath $config -Encoding ascii
    npm.cmd run audit:deps
    if ($LASTEXITCODE) { throw "Audit dependensi belum lulus." }
    npm.cmd run tauri -- build --ci --bundles nsis --config $config
    if ($LASTEXITCODE) { throw 'Build atau penandatanganan gagal.' }
} finally {
    if (Test-Path -LiteralPath $config) { Remove-Item -LiteralPath $config }
}

Assert-ReleaseSignature (Join-Path $release 'mas-rudex.exe')
Assert-ReleaseSignature $setup
$nsis = Get-Content (Join-Path $release 'nsis\x64\installer.nsi') -Raw
if (!$nsis.Contains('!insertmacro NSIS_HOOK_PREUNINSTALL') -or !$nsis.Contains('windows-hooks.nsh')) {
    throw 'Hook pencopotan tidak ditemukan di installer yang dibangun.'
}
if ($nsis -notmatch "(?im)^!define UNINSTALLERSIGNCOMMAND .*$thumbprint" -or !$nsis.Contains('!uninstfinalize')) {
    throw 'NSIS tidak menyiapkan tanda tangan untuk uninstaller.'
}
& "$PSScriptRoot\test-uninstall.ps1"
New-Item -ItemType Directory -Force -Path (Split-Path -Parent $output) | Out-Null
[IO.File]::Copy($setup, $output, $false)
Get-FileHash -LiteralPath $output -Algorithm SHA256

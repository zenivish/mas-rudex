# Berkontribusi ke Mas Rudex

Baca [pedoman perilaku](CODE_OF_CONDUCT.md) sebelum berdiskusi. Pilih [laporan bug atau usulan fitur](https://github.com/zenivish/mas-rudex/issues/new/choose) untuk membuka issue.

Untuk melaporkan bug, [cari issue serupa](https://github.com/zenivish/mas-rudex/issues) dulu. Sertakan versi Mas Rudex, sistem operasi, langkah untuk mengulang masalah, hasil yang kamu harapkan dan apa yang terjadi. Kalau menyangkut keamanan, gunakan [jalur privat](SECURITY.md).

## Menyiapkan perubahan

1. Fork repo ini, lalu clone fork milikmu. Ikuti [petunjuk Windows](../README.md#jalankan-dari-kode) mulai dari `npm.cmd ci`.
2. Buat cabang dari `main`. Fokus pada satu masalah. Untuk perubahan besar seperti format cadangan, diskusikan rencananya di issue dulu.
3. Gunakan data simulasi. Jangan unggah database, ekspor JSON pribadi, log mentah, QR, kunci API, kunci penandatanganan atau indeks lokal. Pilih berkas satu per satu dengan `git add <berkas>`, lalu periksa `git diff --cached`. Aturan pengecualian lokal di `.git/info/exclude` tidak ikut saat repo di-clone.

Kalau folder proyek tersinkron ke OneDrive, kamu bisa mengarahkan hasil kompilasi Rust ke folder lokal dengan menjalankan `$env:CARGO_TARGET_DIR = Join-Path $env:LOCALAPPDATA 'MasRudexBuild\target'` di PowerShell sebelum kompilasi. Pengaturan ini berlaku selama sesi terminal tersebut.

## Menguji perubahan

Jalankan dari folder utama proyek dengan Node.js 24 dan Rust stable.

```powershell
npm.cmd run audit:deps
npm.cmd run test:node
npm.cmd run build
cargo fmt --manifest-path src-tauri/Cargo.toml --check
cargo test --locked --manifest-path src-tauri/Cargo.toml --lib
cargo clippy --locked --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
```

Build mencakup pemeriksaan Svelte. Tes Node memeriksa agenda, pembaca jadwal, rencana Agen AI, dan peta kode. Tes Rust memakai database sementara. Tambahkan tes yang mengulang bug jika kamu mengubah logika.

Untuk perubahan antarmuka, coba navigasi keyboard dan layar sempit. Untuk impor atau pemulihan, pastikan pembatalan dan masukan yang ditolak mempertahankan data lama. Lihat [alur build APK tanpa tanda tangan](workflows/android.yml) untuk pengujian Android.

## Rilis Windows

Untuk rilis resmi lewat SignPath Foundation, ikuti [panduan GitHub Actions](SIGNPATH.md) dan [Code signing policy](../CODE_SIGNING.md). Sebelum program aktif, gunakan mode manual untuk menguji build tanpa sertifikat.

### Sertifikat lokal terpisah

Pakai PowerShell 7, Windows SDK dengan SignTool, dan sertifikat *code signing* dari penerbit tepercaya. Sertifikat beserta akses kunci privatnya harus tersedia di `Cert:\CurrentUser\My`. Pilih sertifikat lewat thumbprint. Jangan simpan kunci atau sandi di repo.

```powershell
Get-ChildItem Cert:\CurrentUser\My -CodeSigningCert | Select-Object Subject, Thumbprint, NotAfter
$env:MAS_RUDEX_SIGNING_THUMBPRINT = 'THUMBPRINT_SERTIFIKAT'
npm.cmd run release:windows
```

Naikkan versi sebelum rilis. Skrip meminta Tauri menandatangani aplikasi, uninstaller NSIS dan installer dengan SHA-256 serta timestamp. Skrip memeriksa tanda tangan aplikasi dan installer, konfigurasi penandatanganan uninstaller, lalu menjalankan simulasi pencopotan. Hanya paket yang lolos yang disalin ke `outputs`. Simpan SHA-256 yang tercetak untuk catatan rilis. Jangan unggah build percobaan dari `target`.

Di mesin uji terpisah, pasang paket dengan data simulasi dan periksa tanda tangan `uninstall.exe` menggunakan `Get-AuthenticodeSignature`. Coba copot saat aplikasi terbuka, lalu tutup dan coba lagi. Pastikan data tetap ada jika opsi hapus data tidak dipilih. Ulangi di mesin dengan McAfee aktif. Uninstaller versi lama tetap memakai perilaku lamanya.

Untuk mencoba tanpa sertifikat, jalankan `npm.cmd run tauri -- build --ci --bundles nsis --no-sign` lalu `pwsh -File scripts/test-uninstall.ps1`. Tes menggunakan file sementara dan tidak memasang Mas Rudex. [SmartScreen](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/smartscreen-reputation) masih bisa memperingatkan pengguna saat reputasi paket atau penerbit belum terbentuk.

## Membuka pull request

Pilih `main` sebagai tujuan. Jelaskan masalahnya, perubahan yang kamu buat dan hasil uji. Sebutkan perangkat atau skenario yang belum kamu coba. Untuk perubahan tampilan, sertakan tangkapan layar dengan data simulasi.

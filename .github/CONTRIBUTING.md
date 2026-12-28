# Berkontribusi ke Mas Rudex

Untuk melaporkan bug, [cari issue serupa](https://github.com/zenivish/mas-rudex/issues) dulu. Sertakan versi Mas Rudex, sistem operasi, langkah untuk mengulang masalah, hasil yang kamu harapkan dan apa yang terjadi. Kalau menyangkut keamanan, gunakan [jalur privat](SECURITY.md).

## Menyiapkan perubahan

1. Fork repo ini, lalu clone fork milikmu. Ikuti [petunjuk Windows](../README.md#jalankan-dari-kode) mulai dari `npm.cmd ci`.
2. Buat cabang dari `main`. Fokus pada satu masalah. Untuk perubahan besar seperti format cadangan, diskusikan rencananya di issue dulu.
3. Gunakan data simulasi. Jangan unggah database, ekspor JSON pribadi, log mentah, QR, kunci API, kunci penandatanganan atau indeks lokal. Pilih berkas satu per satu dengan `git add <berkas>`, lalu periksa `git diff --cached`. Aturan pengecualian lokal di `.git/info/exclude` tidak ikut saat repo di-clone.

Kalau folder proyek tersinkron ke OneDrive, kamu bisa mengarahkan hasil kompilasi Rust ke folder lokal dengan menjalankan `$env:CARGO_TARGET_DIR = Join-Path $env:LOCALAPPDATA 'MasRudexBuild\target'` di PowerShell sebelum kompilasi. Pengaturan ini berlaku selama sesi terminal tersebut.

## Menguji perubahan

Jalankan dari folder utama proyek dengan Node.js 24 dan Rust stable.

```powershell
npm.cmd run test:node
npm.cmd run build
cargo fmt --manifest-path src-tauri/Cargo.toml --check
cargo test --locked --manifest-path src-tauri/Cargo.toml --lib
cargo clippy --locked --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
```

Build mencakup pemeriksaan Svelte. Tes Node memeriksa agenda, pembaca jadwal dan peta kode. Tes Rust memakai database sementara. Tambahkan tes yang mengulang bug jika kamu mengubah logika.

Untuk perubahan antarmuka, coba navigasi keyboard dan layar sempit. Untuk impor atau pemulihan, pastikan pembatalan dan masukan yang ditolak mempertahankan data lama. Lihat [alur build APK tanpa tanda tangan](workflows/android.yml) untuk pengujian Android.

## Membuka pull request

Pilih `main` sebagai tujuan. Jelaskan masalahnya, perubahan yang kamu buat dan hasil uji. Sebutkan perangkat atau skenario yang belum kamu coba. Untuk perubahan tampilan, sertakan tangkapan layar dengan data simulasi.

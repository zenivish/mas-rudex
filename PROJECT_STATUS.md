# Serah terima Mas Rudex

Rilis terbaru [v0.13.0](https://github.com/zenivish/mas-rudex/releases/tag/v0.13.0) di repo privat zenivish/mas-rudex, commit `6d27385`. Installer Windows x64 dan APK Android ARM sudah terbit.

Aplikasi mahasiswa gratis, data lokal tanpa akun, Windows x64 dan Android ARM. Tampilan gelap minimalis, warna bisa diganti. AI opsional dengan penyedia pilihan pengguna.

## Peta singkat

- Svelte 5 dan TypeScript di src/App.svelte. Perintah Tauri 2 masuk melalui src-tauri/src/lib.rs. Rust membuka SQLite lewat db.rs. Migrasi 008 menambahkan academic_events. Cadangan format 5 tetap bisa membaca format 1–4.
- Agenda, jadwal, tugas dan estimasi ada di Agenda.svelte, Tugas.svelte, academics.rs, schedule.rs dan tasks.rs.
- Ai.svelte dan ai.rs menangani profil serta deteksi localhost 11434 dan 1234. Agent.svelte dan Capture.svelte menyatukan chat, lampiran dan pemeriksaan perubahan. src/lib/campus.ts membaca tabel jadwal dan kalender. ocr.rs memakai OCR Windows. capture.rs dan schedule.rs memvalidasi revisi dan melewati hari libur untuk seri baru. Study dan Workspace menangani belajar dan laporan.
- Data.svelte dan Sync.svelte memakai lan.rs untuk salinan lewat Wi-Fi terenkripsi dengan QR dua menit. transfer.rs memvalidasi dan memulihkan setelah konfirmasi. Satu arah per sesi, mengganti seluruh data akademik penerima. Ekspor kedua perangkat dahulu. Profil AI dan tema tetap lokal.

## Kandidat berikutnya

1. Prioritaskan uji model AI sungguhan dan HP fisik dengan [daftar uji v0.13](docs/uji-v013.md) dan [uji Wi-Fi](docs/uji-v012.md). v0.13 lulus 38 tes Rust, 2 tes pembaca, simulasi Edge dan verifikasi kedua paket rilis. Pemasangan dan kamera asli belum diuji di versi ini.
2. Pertimbangkan penyimpanan aman profil Android yang sekarang hanya ada di memori. Pengingat Android masih di dalam aplikasi.
3. Rancang penanganan konflik dan pemulihan sebelum sinkronisasi otomatis. Jangan otomatis menimpa data kedua perangkat.

## Verifikasi

`npm run build` mencakup pemeriksaan Svelte. Di src-tauri jalankan `cargo fmt --check`, `cargo test --lib` dan `cargo clippy --all-targets -- -D warnings`. Build Android memakai .github/workflows/android.yml lalu penandatanganan lokal. Pertahankan kunci lama di luar repo. Uji pembaca dengan `node --test scripts/campus.test.mjs` di Node 24+. Baca [alur Rust v0.13](docs/uji-v013.md) atau [panduan sinkronisasi](docs/belajar-rust-v012.md).

## Catatan token Codex

| Versi dan lingkup | Input baru | Cache | Output |
| --- | ---: | ---: | ---: |
| v0.12 Android, Wi-Fi, chat dan deteksi lokal, sebelum aturan hemat | 142.475 | 28.620.594 | 44.121 |
| v0.13 rekomendasi, agen, jadwal, OCR, kalender dan uji lokal hingga publikasi GitHub Releases | 145.295 | 23.148.380 | 57.618 |

Angka dasar berasal dari selisih penghitung sesi antara permintaan v0.12 dan permintaan audit. Tambahkan satu baris setelah setiap versi. Lingkup kedua versi berbeda sehingga belum cukup untuk menilai target penghematan.

# Serah terima Mas Rudex

Rilis terakhir [v0.12.0](https://github.com/zenivish/mas-rudex/releases/tag/v0.12.0) di main, commit 5d72d48. Repo privat zenivish/mas-rudex. Belum mulai v0.13. Lanjutkan di chat baru sesuai arahan pengguna.

Aplikasi mahasiswa gratis, data lokal tanpa akun, Windows x64 dan Android ARM. Tampilan gelap minimalis, warna bisa diganti. AI opsional dengan penyedia pilihan pengguna.

## Peta singkat

- Svelte 5 dan TypeScript di src/App.svelte. Perintah Tauri 2 masuk melalui src-tauri/src/lib.rs. Rust membuka SQLite lewat db.rs. Skema v0.12 sama dengan v0.11.
- Agenda, jadwal, tugas dan estimasi ada di Agenda.svelte, Tugas.svelte, academics.rs, schedule.rs dan tasks.rs.
- Ai.svelte dan ai.rs menangani profil serta deteksi localhost 11434 dan 1234. Agent.svelte memakai halaman chat penuh. Capture, Study dan Workspace menangani impor, belajar dan laporan.
- Data.svelte dan Sync.svelte memakai lan.rs untuk salinan lewat Wi-Fi terenkripsi dengan QR dua menit. transfer.rs memvalidasi dan memulihkan setelah konfirmasi. Satu arah per sesi, mengganti seluruh data akademik penerima. Ekspor kedua perangkat dahulu. Profil AI dan tema tetap lokal.

## Kandidat v0.13

1. Prioritaskan uji HP fisik memakai [daftar uji](docs/uji-v012.md). v0.12 lulus 35 tes Rust dan simulasi dua proses. Kamera dan pemasangan nyata belum diuji.
2. Pertimbangkan penyimpanan aman profil Android yang sekarang hanya ada di memori. Pengingat Android masih di dalam aplikasi.
3. Rancang penanganan konflik dan pemulihan sebelum sinkronisasi otomatis. Jangan otomatis menimpa data kedua perangkat.

## Verifikasi

`npm run build` mencakup pemeriksaan Svelte. Di src-tauri jalankan `cargo fmt --check`, `cargo test --lib` dan `cargo clippy --all-targets -- -D warnings`. Build Android memakai .github/workflows/android.yml lalu penandatanganan lokal. Pertahankan kunci lama di luar repo. Catatan Rust ada di [panduan v0.12](docs/belajar-rust-v012.md).

## Catatan token Codex

| Versi dan lingkup | Input baru | Cache | Output |
| --- | ---: | ---: | ---: |
| v0.12 Android, Wi-Fi, chat dan deteksi lokal, sebelum aturan hemat | 142.475 | 28.620.594 | 44.121 |

Angka dasar berasal dari selisih penghitung sesi antara permintaan v0.12 dan permintaan audit. Tambahkan satu baris setelah setiap versi. Belum ada hasil penghematan terukur.

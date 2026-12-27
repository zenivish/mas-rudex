# Serah terima Mas Rudex

[Mas Rudex v1.4.1](https://github.com/zenivish/mas-rudex/releases/tag/v1.4.1) untuk Windows x64 dan Android ARM. Build dari commit `849a369` di [zenivish/mas-rudex](https://github.com/zenivish/mas-rudex). Installer dan APK sudah diverifikasi, termasuk kecocokan sertifikat Android dengan v0.13.0. Lulus 40 tes Rust, 7 tes Node, fmt, Clippy, build Svelte dan simulasi Edge di 9 lebar. Lihat [hasil uji](docs/uji-v141.md). Belum dipasang atau diuji di HP fisik.

Dasbor dan kalender membaca tugas serta jadwal lewat satu perintah `agenda_data` di lib.rs dan satu transaksi `db::agenda`. Halaman Tugas tetap memakai `task_data` untuk prioritas. Tema.svelte menyimpan ukuran teks 90–125% per perangkat.

Graphify mencakup Svelte, TypeScript dan Rust. Jalankan `node scripts/map.cjs --update` bila perlu, lalu `node scripts/map.cjs --flow agenda_data`. Opsi lain ada di AGENTS.md.

Aplikasi mahasiswa gratis, data lokal tanpa akun, Windows x64 dan Android ARM. Tampilan gelap minimalis, warna bisa diganti. AI opsional dengan penyedia pilihan pengguna.

Kode Mas Rudex memakai [MIT](LICENSE) atas nama zenivish. [Panduan pengguna](PANDUAN.md), [kontribusi dan tes Windows](CONTRIBUTING.md) serta [pelaporan keamanan](SECURITY.md) terpisah dari README. CI memeriksa push dan pull request ke main. Persiapan open source lulus 40 tes Rust, 7 tes Node, fmt, Clippy dan build Svelte. Kode aplikasi dan paket v1.4.1 tetap sama.

## Peta singkat

- Svelte 5 dan TypeScript di src/App.svelte. Perintah Tauri 2 masuk melalui src-tauri/src/lib.rs. Rust membuka SQLite lewat db.rs. Migrasi 008 menambahkan academic_events. Cadangan format 5 tetap bisa membaca format 1–4.
- Agenda, jadwal, tugas dan estimasi ada di Agenda.svelte, Tugas.svelte, academics.rs, schedule.rs dan tasks.rs.
- Dasbor memakai lib/agenda.ts untuk minggu Senin–Minggu dan progres berdasarkan hari. DashboardSettings.svelte menyimpan urutan bagian di localStorage per perangkat. EventEditor.svelte mengirim save_event ke db.rs. Rust memeriksa rentang semester dan versi lama kegiatan sebelum menulis dalam transaksi. Format cadangan tetap 5.
- Deteksi lokal di ai.rs memeriksa port bawaan dan port profil lokal tersimpan secara paralel. Ollama memakai /api/tags dengan cadangan /v1/models. Ai.svelte menampilkan hasil tiap port. Uji memakai server simulasi, tanpa kunci atau data pengguna.
- Ai.svelte dan ai.rs menangani profil serta deteksi localhost 11434 dan 1234. Agent.svelte dan Capture.svelte menyatukan chat, lampiran dan pemeriksaan perubahan. src/lib/campus.ts membaca tabel jadwal dan kalender. ocr.rs memakai OCR Windows. capture.rs dan schedule.rs memvalidasi revisi dan melewati hari libur untuk seri baru. Study dan Workspace menangani belajar dan laporan.
- Data.svelte dan Sync.svelte memakai lan.rs untuk salinan lewat Wi-Fi terenkripsi dengan QR dua menit. transfer.rs memvalidasi dan memulihkan setelah konfirmasi. Satu arah per sesi, mengganti seluruh data akademik penerima. Ekspor kedua perangkat dahulu. Profil AI dan tema tetap lokal.

## Kandidat berikutnya

1. Prioritaskan uji model AI sungguhan dan HP fisik dengan [daftar uji v0.13](docs/uji-v013.md) dan [uji Wi-Fi](docs/uji-v012.md). v0.13 lulus 38 tes Rust, 2 tes pembaca, simulasi Edge dan verifikasi kedua paket rilis. Pemasangan dan kamera asli belum diuji di versi ini.
2. Pertimbangkan penyimpanan aman profil Android yang sekarang hanya ada di memori. Pengingat Android masih di dalam aplikasi.
3. Rancang penanganan konflik dan pemulihan sebelum sinkronisasi otomatis. Jangan otomatis menimpa data kedua perangkat.

## Verifikasi

`npm run build` mencakup pemeriksaan Svelte. Di src-tauri jalankan `cargo fmt --check`, `cargo test --lib` dan `cargo clippy --all-targets -- -D warnings`. Build Android memakai .github/workflows/android.yml lalu penandatanganan lokal. Pertahankan kunci lama di luar repo. Uji pembaca, dasbor dan peta kode dengan `npm run test:node` di Node 24+. Baca [alur Rust v0.13](docs/uji-v013.md) atau [panduan sinkronisasi](docs/belajar-rust-v012.md).

## Catatan token Codex

| Versi dan lingkup | Input baru | Cache | Output |
| --- | ---: | ---: | ---: |
| v0.12 Android, Wi-Fi, chat dan deteksi lokal, sebelum aturan hemat | 142.475 | 28.620.594 | 44.121 |
| v0.13 rekomendasi, agen, jadwal, OCR, kalender dan uji lokal hingga publikasi GitHub Releases | 145.295 | 23.148.380 | 57.618 |
| v1.4.0 dari awal coding Windows, dasbor, kalender, deteksi AI, uji simulasi dan installer lokal | 61.075 | 4.811.249 | 22.033 |
| Setelah v1.4.0, UI, ukuran teks dan Graphify. Data tidak lengkap, hitungan awal baru tersedia setelah pembacaan pertama | 52.429 | 3.325.074 | 13.314 |
| v1.4.1, Graphify lintas bahasa, optimasi dan uji agenda, build dan verifikasi dua paket sebelum publikasi | 47.384 | 9.676.041 | 20.804 |
| Setelah v1.4.1, audit riwayat, lisensi MIT, dokumentasi, CI dan tes lokal sebelum publikasi. Data awal tidak lengkap karena penghitung baru tersedia setelah pembacaan pertama | 29.794 | 1.410.889 | 9.169 |

Angka dasar berasal dari selisih penghitung sesi antara permintaan v0.12 dan permintaan audit. Tambahkan satu baris setelah setiap versi. Lingkup kedua versi berbeda sehingga belum cukup untuk menilai target penghematan.

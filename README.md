# Mas Rudex

Mas Rudex adalah agenda kuliah untuk Windows dan Android. Kamu bisa mencatat tugas, melihat jadwal kelas dan menyusun laporan tanpa akun atau koneksi internet. Data kuliah tersimpan di perangkatmu.

**Unduh v1.4.1** · [Windows x64 (.exe)](https://github.com/zenivish/mas-rudex/releases/download/v1.4.1/Mas-Rudex-1.4.1-Setup.exe) · [Android ARM64 dan ARMv7 (.apk)](https://github.com/zenivish/mas-rudex/releases/download/v1.4.1/Mas-Rudex-1.4.1.apk) · [SHA-256 dan hasil uji](docs/uji-v141.md)

![Dasbor Mas Rudex dengan jadwal kelas, minggu ujian dan tenggat tugas dari data simulasi](docs/dasbor-v141.png)

## Mulai pakai

1. [Buat semester](docs/PANDUAN.md#mulai-mengatur-kuliah) dan pilih zona waktu kampus. Kalau baru tahu judul tugas, kamu bisa langsung menekan **Catat tugas**.
2. Tambahkan kelas satu per satu atau [impor jadwal](docs/PANDUAN.md#impor-jadwal-dan-kalender). Periksa hasilnya sebelum menyimpan.
3. Buka **Hari ini** untuk melihat kelas berikutnya dan tenggat terdekat. [Atur dasbor](docs/PANDUAN.md#atur-dasbor-dan-ukuran-teks) sesuai kebutuhanmu.

**Sebelum memperbarui atau pindah perangkat**, buka **Data → Ekspor JSON** dan simpan cadangan. [Sinkronisasi Wi-Fi](docs/PANDUAN.md#sinkronisasi-lokal-lewat-wi-fi) mengganti seluruh data akademik di perangkat penerima. Jika kedua perangkat berisi perubahan, ekspor data keduanya dulu.

[AI](docs/PANDUAN.md#menghubungkan-ai) bersifat opsional. Kamu bisa memakai model lokal atau layanan cloud. Saat memakai cloud, periksa **Data yang dikirim** sebelum mengirim pertanyaan. Di Android, sambungkan lagi profil AI setelah proses aplikasi berhenti.

**Pratinjau v1.5.0** · [Pengingat Windows dan Android](docs/PANDUAN.md#notifikasi-saat-aplikasi-ditutup) bisa muncul setelah aplikasi ditutup. Fitur ini belum ada di unduhan v1.4.1.

Baca [panduan lengkap](docs/PANDUAN.md) untuk mengatur prioritas, menulis laporan, belajar dari tugas dan memulihkan cadangan.

## Jalankan dari kode

Siapkan [prasyarat Tauri untuk Windows](https://v2.tauri.app/start/prerequisites/), [Rust stable MSVC](https://rustup.rs/) dan [Node.js 24 LTS](https://nodejs.org/en/download). Jalankan di PowerShell.

```powershell
git clone https://github.com/zenivish/mas-rudex.git
cd mas-rudex
npm.cmd ci
npm.cmd run tauri dev
```

**Versi pengembangan dan rilis memakai database yang sama** jika dijalankan dari akun Windows yang sama. Gunakan akun Windows terpisah untuk mencoba aplikasi dengan data simulasi. Tes otomatis memakai data uji.

Antarmuka Svelte 5 dan TypeScript memanggil [perintah Tauri 2](src-tauri/src/lib.rs). Rust memeriksa masukan dan menjalankan [transaksi SQLite](src-tauri/src/db.rs). Lihat [contoh alur agenda](docs/uji-v141.md#alur-agenda) dan [panduan belajar Rust](docs/PANDUAN.md#belajar-rust).

## Ikut berkontribusi

Baca [cara menguji dan mengirim perubahan](.github/CONTRIBUTING.md) atau [buka issue](https://github.com/zenivish/mas-rudex/issues) untuk melaporkan bug. Untuk celah keamanan, ikuti [panduan pelaporan privat](.github/SECURITY.md).

## Lisensi

Kode Mas Rudex menggunakan [lisensi MIT](LICENSE) © 2026 zenivish. Font IBM Plex Sans, Newsreader dan ikon Lucide mengikuti [lisensi masing-masing](public/licenses).

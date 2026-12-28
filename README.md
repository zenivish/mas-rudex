# Mas Rudex

[![CI Windows](https://github.com/zenivish/mas-rudex/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/zenivish/mas-rudex/actions/workflows/ci.yml) · [Rilis terbaru](https://github.com/zenivish/mas-rudex/releases/latest) · [Panduan pengguna](docs/PANDUAN.md) · [Kontribusi](.github/CONTRIBUTING.md)

Agenda kuliah untuk **Windows dan Android**. Lihat kelas berikutnya, catat tenggat tugas, dan susun laporan tanpa akun atau koneksi internet. Data kuliah tersimpan di perangkatmu.

## Unduh v1.6.0

| Perangkat | Unduhan | Sebelum memasang |
| --- | --- | --- |
| Windows x64 | [Installer .exe](https://github.com/zenivish/mas-rudex/releases/download/v1.6.0/Mas-Rudex-1.6.0-Setup.exe) | Installer belum ditandatangani. Windows bisa menampilkan peringatan penerbit tidak dikenal. |
| Android ARM64 dan ARMv7 | [Aplikasi .apk](https://github.com/zenivish/mas-rudex/releases/download/v1.6.0/Mas-Rudex-1.6.0.apk) | APK memakai sertifikat yang sama dengan v1.5.0. |

[Petunjuk instalasi dan pembaruan](docs/PANDUAN.md#pasang-atau-perbarui) · [SHA-256](https://github.com/zenivish/mas-rudex/releases/download/v1.6.0/SHA256SUMS.txt) · [Catatan rilis](https://github.com/zenivish/mas-rudex/releases/tag/v1.6.0)

**Sudah memakai Mas Rudex?** [Ekspor cadangan](docs/PANDUAN.md#cadangan-dan-pindah-laptop) sebelum memperbarui. Simpan kata sandi ekspor secara terpisah.

![Dasbor Hari ini dengan contoh jadwal Basis Data dan Struktur Data di samping tiga tenggat tugas](docs/hari-ini.png)

## Mulai pakai

1. Buka **Hari ini** dan buat semester. Kalau baru mau mencatat satu tugas, pilih **Lewati** lalu **Catat tugas**.
2. [Tambahkan kelas pertama](docs/PANDUAN.md#coba-jadwal-pertamamu) atau [impor jadwal kampus](docs/PANDUAN.md#impor-jadwal-dan-kalender).
3. Pilih **Catat tugas**, isi tenggat, lalu cek **Tenggat terdekat**. Untuk mencoba pengingat, buka **ikon lonceng → Uji notifikasi**.

## Panduan singkat

| Aku ingin… | Buka panduan |
| --- | --- |
| Mengatur beban kuliah | [Prioritas tugas](docs/PANDUAN.md#estimasi-dan-smart-priority) · [Pengingat](docs/PANDUAN.md#notifikasi-saat-aplikasi-ditutup) |
| Mengerjakan tugas | [Menulis laporan](docs/PANDUAN.md#menulis-laporan) · [Belajar dari tugas](docs/PANDUAN.md#belajar-dari-tugasmu) |
| Menjaga data | [Kunci aplikasi](docs/PANDUAN.md#kunci-aplikasi) · [Cadangan dan pemulihan](docs/PANDUAN.md#cadangan-dan-pindah-laptop) |
| Memindahkan data ke HP | [Sinkronisasi Wi-Fi](docs/PANDUAN.md#sinkronisasi-lokal-lewat-wi-fi) mengganti data perangkat penerima. Ekspor kedua perangkat dulu. |
| Mencoba AI | [Hubungkan model lokal atau cloud](docs/PANDUAN.md#menghubungkan-ai) · [Tinjau rencana di Windows](docs/PANDUAN.md#agen-akademik) |

AI bersifat opsional. Periksa **Data yang dikirim** sebelum memakai layanan cloud. Di Android, sambungkan kembali profil AI setelah proses aplikasi berhenti.

[Privasi dan pencopotan](PRIVACY.md) · [Kebijakan penandatanganan Windows](CODE_SIGNING.md)

## Jalankan dari kode

**Versi pengembangan dan rilis memakai database yang sama** jika dijalankan dari akun Windows yang sama. Gunakan akun Windows terpisah untuk mencoba aplikasi dengan data simulasi. Tes otomatis memakai data uji. Tutup versi lain sebelum mengaktifkan [kunci aplikasi](docs/PANDUAN.md#kunci-aplikasi). Versi lama tidak bisa membaca database terkunci.

Siapkan [prasyarat Tauri untuk Windows](https://v2.tauri.app/start/prerequisites/), [Rust stable MSVC](https://rustup.rs/) dan [Node.js 24 LTS](https://nodejs.org/en/download). Jalankan di PowerShell.

```powershell
git clone https://github.com/zenivish/mas-rudex.git
Set-Location mas-rudex
npm.cmd ci
npm.cmd run tauri dev
```

Antarmuka Svelte 5 dan TypeScript memanggil [perintah Tauri 2](src-tauri/src/lib.rs). Rust memeriksa masukan dan menjalankan [transaksi SQLite](src-tauri/src/db.rs).

## Ikut berkontribusi

Baca [cara menguji dan mengirim perubahan](.github/CONTRIBUTING.md) atau [buka issue](https://github.com/zenivish/mas-rudex/issues/new/choose) untuk melaporkan bug. Untuk celah keamanan, ikuti [panduan pelaporan privat](.github/SECURITY.md).

## Lisensi

Kode Mas Rudex menggunakan [lisensi MIT](LICENSE) © 2026 zenivish. Font IBM Plex Sans, Newsreader dan ikon Lucide mengikuti [lisensi masing-masing](public/licenses).

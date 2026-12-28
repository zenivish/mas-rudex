# Mas Rudex

[![CI Windows](https://github.com/zenivish/mas-rudex/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/zenivish/mas-rudex/actions/workflows/ci.yml) · [Rilis terbaru](https://github.com/zenivish/mas-rudex/releases/latest) · [Panduan pengguna](docs/PANDUAN.md) · [Kontribusi](.github/CONTRIBUTING.md)

Mas Rudex adalah aplikasi agenda kuliah untuk **Windows dan Android**. Kamu bisa mengatur jadwal satu semester, mencatat tugas dari dosen, dan menulis laporan langsung dari tugas yang sedang dikerjakan. Jadwal, tugas, dan laporan bisa dipakai **tanpa akun dan tanpa internet**.

Misalnya, laporan praktikum harus dikumpulkan sore ini, tapi kamu masih punya dua kelas. Di **Hari ini**, kamu bisa melihat jam kelas dan tenggat berdampingan. Di **Tugas**, Mas Rudex memperhitungkan waktu kuliah dan sisa pekerjaan saat mengurutkan tugas. Dari sana kamu bisa membuka laporan dan melanjutkan tulisanmu.

[Mulai pakai](#mulai-pakai) · [Jadwal dan tugas](#jadwal-dan-tugas) · [Laporan](#menulis-laporan) · [Fitur AI](#fitur-ai) · [Data dan perangkat](#data-dan-perangkat) · [Untuk pengembang](#jalankan-dari-kode)

## Unduh v1.6.0

| Perangkat | Unduhan | Sebelum memasang |
| --- | --- | --- |
| Windows x64 | [Installer .exe](https://github.com/zenivish/mas-rudex/releases/download/v1.6.0/Mas-Rudex-1.6.0-Setup.exe) | Installer belum ditandatangani. Windows bisa menampilkan peringatan penerbit tidak dikenal. |
| Android ARM64 dan ARMv7 | [Aplikasi .apk](https://github.com/zenivish/mas-rudex/releases/download/v1.6.0/Mas-Rudex-1.6.0.apk) | APK memakai sertifikat yang sama dengan v1.5.0. |

[Petunjuk instalasi dan pembaruan](docs/PANDUAN.md#pasang-atau-perbarui) · [SHA-256](https://github.com/zenivish/mas-rudex/releases/download/v1.6.0/SHA256SUMS.txt) · [Catatan rilis](https://github.com/zenivish/mas-rudex/releases/tag/v1.6.0)

**Sudah memakai Mas Rudex?** [Ekspor cadangan](docs/PANDUAN.md#cadangan-dan-pindah-laptop) sebelum memperbarui. Simpan kata sandi ekspor secara terpisah.

![Dasbor Hari ini dengan contoh jadwal Basis Data dan Struktur Data di samping tiga tenggat tugas](docs/hari-ini.png)

## Mulai pakai

1. **Pasang aplikasi.** Di Windows, jalankan installer `.exe`. Di Android, buka file `.apk` dari folder Unduhan. Kalau sudah punya cadangan dari perangkat lain, pilih **Punya cadangan? → Impor JSON** saat pertama membuka aplikasi.
2. **Buat semester** di halaman **Hari ini**. Isi rentang tanggal dan zona waktu kampus. Semester pertama langsung aktif. Kalau cuma ingin mencatat tugas, pilih **Lewati → Catat tugas** dan simpan sebagai draf.
3. **Masukkan jadwal.** Tambahkan kelas di **Mata kuliah**, lalu buka **Jadwal → Tambah pertemuan**. Pilih **Ulangi setiap minggu** untuk kelas rutin. Sudah punya PDF dari kampus? Gunakan [impor jadwal](#jadwal-dan-tugas).
4. **Catat tugas pertama.** Isi judul, pilih mata kuliah, dan masukkan tenggat. Buka **Hari ini** untuk mengecek apakah tugas muncul di tanggal yang tepat.
5. **Coba pengingat.** Tekan **ikon lonceng → Uji notifikasi** dan izinkan notifikasi di perangkat. Jika pengingat terlambat atau tidak muncul, ikuti [pemeriksaan izin Windows dan Android](docs/PANDUAN.md#notifikasi-saat-aplikasi-ditutup).

## Jadwal dan tugas

### Mengatur kelas selama satu semester

Di **Hari ini**, pilih tanggal pada baris mingguan untuk melihat kelas dan tenggat pada hari itu. Kalau satu sesi kuliah pindah ruangan, buka **Jadwal** dan edit pertemuan tersebut. Pertemuan minggu berikutnya bisa tetap mengikuti jadwal semula. Untuk kelas yang ditiadakan, pilih **Batalkan** agar riwayatnya tetap ada.

Kalau kampus membagikan PDF, buka **Agen AI → Impor jadwal atau kalender**. Mas Rudex bisa membaca tabel aSc yang dikenali langsung di perangkat, tanpa profil AI. Pilih kelasmu, lalu periksa jam, dosen, ruangan, tanggal ujian, dan hari libur di pratinjau. Di Windows, pembaca teks bawaan juga bisa membantu membaca hasil pindai. Kalau formatnya tidak terbaca, kamu tetap bisa memasukkan jadwal secara manual.

[Contoh jadwal pertama](docs/PANDUAN.md#coba-jadwal-pertamamu) · [Impor PDF dan kalender](docs/PANDUAN.md#impor-jadwal-dan-kalender) · [Atur tampilan dasbor](docs/PANDUAN.md#atur-dasbor-dan-ukuran-teks)

### Memilih tugas yang perlu dikerjakan dulu

Dosen baru menyebut judul tugas? Simpan sebagai **draf**. Setelah instruksinya lengkap, tambahkan kelas, tenggat, ketentuan, tautan pengumpulan, dan daftar langkah. Draf yang belum terhubung ke kelas tetap terlihat saat kamu berganti semester.

Misalnya, kamu memperkirakan **Laporan praktikum SQL** butuh 120 menit. Kamu membaginya menjadi tiga langkah yang sama berat.

- [x] Menjalankan kueri dan menyimpan hasilnya
- [ ] Membandingkan hasil kedua kueri
- [ ] Menulis kesimpulan

Setelah satu langkah dicentang, estimasi tersisa **80 menit**. Kalau tenggatnya empat jam lagi dan kamu masih punya kelas 90 menit, waktu cadanganmu tinggal **70 menit**. Perhitungan ini menganggap setiap langkah sama berat, jadi sesuaikan estimasi jika bagian tersulit masih tersisa.

Aktifkan **Smart Priority** di **Tugas → Aktif** untuk mengurutkan pekerjaan. Tugas yang sudah terlambat didahulukan. Untuk tugas lain, Mas Rudex mempertimbangkan waktu yang tersisa setelah dikurangi jam kuliah dan estimasi pekerjaan. Menandai prioritas tinggi juga menaikkan urutan tugas. Perhitungan ini berjalan di perangkat tanpa AI.

[Detail perhitungan prioritas](docs/PANDUAN.md#estimasi-dan-smart-priority) · [Status tugas dan pengumpulan](docs/PANDUAN.md#dari-draf-sampai-terkumpul)

## Menulis laporan

Buka tugas **Laporan praktikum SQL** tadi, lalu pilih **Buka laporan**. Setiap tugas atau draf yang sudah disimpan punya ruang untuk satu laporan. Saat kembali ke tugas itu, kamu bisa melanjutkan tulisan yang terakhir disimpan.

| Bahan yang kamu punya | Cara memakainya |
| --- | --- |
| Belum ada template | Mulai dari halaman A4. Awali baris dengan `# ` untuk membuat subjudul tebal di Word. |
| Template Word dari dosen | Pilih DOCX. Isi penanda seperti `{{Nama}}` dan `{{NIM}}`, atau sunting paragraf jika template tidak memakai penanda. |
| Petunjuk dalam PDF | Ambil teksnya sebagai bahan tulisan. Tata letak asli PDF tidak ikut disalin. |

Pilih **Simpan laporan** sebelum menutup editor. Saat siap mengumpulkan, pilih **Ekspor DOCX** dan periksa hasilnya di Word. Kirim file lewat kanal yang ditentukan dosen, lalu tandai tugas selesai di Mas Rudex. **Menandai selesai hanya memperbarui catatan di perangkatmu.** Aplikasi tidak mengirim file ke dosen.

[Petunjuk template dan ekspor Word](docs/PANDUAN.md#menulis-laporan)

## Fitur AI

AI bersifat opsional. Kalau ingin mencobanya, buka **Pengaturan AI** dan hubungkan model lokal yang sudah berjalan, misalnya lewat Ollama atau LM Studio, atau pilih penyedia cloud. Di Android, sambungkan kembali profil AI setelah proses aplikasi berhenti.

| Fitur | Contoh penggunaan |
| --- | --- |
| **Asisten belajar** di dalam tugas | Minta penjelasan instruksi praktikum atau usulan langkah kerja. Sunting usulannya sebelum memasukkannya ke checklist. |
| **Bantuan AI** di editor laporan | Pilih satu paragraf pembahasan dan minta perbaikan kalimat. Tinjau hasilnya sebelum memilih **Terapkan** atau **Abaikan**. |
| **Agen AI** | Tanyakan “Besok aku kuliah di mana?” atau minta usulan perubahan tenggat tugas. |
| **Rencana** di Windows | Minta agen mencari waktu kosong dan membuat beberapa tugas atau kegiatan sekaligus. Periksa pratinjau sebelum menyetujui hingga 10 langkah. |

Pencarian waktu kosong di mode **Rencana** memeriksa kelas dan kalender pukul 08.00–20.00. Kalau kamu punya kegiatan yang belum dicatat, periksa lagi saran waktunya. Untuk mengurungkan perubahan, pilih **Batalkan rencana terakhir** sebelum meninggalkan halaman atau memulai percakapan baru.

**Saat memakai cloud**, penyedia AI menerima pertanyaan dan konteks yang kamu sertakan. Periksa **Data yang dikirim** dan keluarkan bagian yang tidak perlu. Cocokkan jawaban dengan instruksi dosen, terutama tanggal dan ketentuan tugas.

[Hubungkan AI](docs/PANDUAN.md#menghubungkan-ai) · [Asisten belajar](docs/PANDUAN.md#belajar-dari-tugasmu) · [Contoh rencana di Windows](docs/PANDUAN.md#menyusun-rencana-di-windows)

## Data dan perangkat

Mas Rudex menyimpan data kuliah di database SQLite pada masing-masing perangkat. Kalau kamu mencatat tugas di laptop, salinan di HP tetap seperti semula sampai kamu memindahkan data. Pilih cara berikut sesuai kebutuhanmu.

### Memindahkan data antara laptop dan HP

Hubungkan kedua perangkat ke Wi-Fi pribadi yang sama. Buka **Data dan cadangan → Sinkronisasi Wi-Fi** di keduanya. Pilih **Kirim** di perangkat dengan data terbaru dan **Terima** di perangkat tujuan. Laptop menampilkan QR untuk dipindai dari HP, termasuk ketika HP yang mengirim data.

**Sinkronisasi mengganti seluruh data akademik di penerima.** Kalau kamu menambah tugas di HP dan menulis laporan di laptop, ekspor keduanya dulu. Tentukan salinan yang ingin dipakai, lengkapi perubahan yang belum ada di sana, lalu periksa ringkasan sebelum memilih **Ganti data dan pulihkan**.

### Mengunci dan mencadangkan data

- **Kunci aplikasi** mengenkripsi database di perangkat. Setelah diaktifkan, aplikasi meminta kata sandi saat dibuka kembali atau setelah sekitar lima menit tanpa aktivitas. Pengingat yang sudah dijadwalkan masih bisa terlihat di layar kunci.
- **Cadangkan** menyimpan salinan di perangkat yang sama. Gunakan **Pulihkan** untuk kembali ke salinan itu.
- **Ekspor terenkripsi** membuat file JSON dengan kata sandi tersendiri. Simpan salinan di luar perangkat supaya tetap bisa dipakai jika laptop atau HP hilang. Tanpa kata sandi ekspor, file tidak bisa dipulihkan.
- **Impor JSON** membuka ekspor terenkripsi maupun cadangan JSON lama. Periksa semester dan jumlah data di pratinjau. Kalau hanya ingin memastikan cadangan bisa dibuka, pilih **Batal**.

[Sinkronisasi Wi-Fi](docs/PANDUAN.md#sinkronisasi-lokal-lewat-wi-fi) · [Kunci aplikasi](docs/PANDUAN.md#kunci-aplikasi) · [Pemulihan cadangan](docs/PANDUAN.md#cadangan-dan-pindah-laptop)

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

### Cara kerja aplikasi

Saat kamu menyimpan tugas, [antarmuka Svelte 5](src/Tugas.svelte) mengirim perubahan lewat perintah Tauri 2. [Kode Rust](src-tauri/src/lib.rs) memeriksa akses dan meneruskan permintaan ke [pengelola tugas](src-tauri/src/tasks.rs). Perubahan disimpan di [SQLite](src-tauri/src/db.rs). Saat kunci aplikasi aktif, [modul penyimpanan](src-tauri/src/security/storage.rs) menyimpan kembali database dalam bentuk terenkripsi.

Untuk menelusuri fitur lain, mulai dari bagian berikut.

| Bagian | Lokasi |
| --- | --- |
| Navigasi, semester aktif, dan dasbor | [App.svelte](src/App.svelte) · [Agenda.svelte](src/Agenda.svelte) |
| Usulan dan penerapan rencana AI | [Agent.svelte](src/Agent.svelte) · [planner.ts](src/lib/planner.ts) · [planner.rs](src-tauri/src/planner.rs) |
| Ekspor dan pemulihan | [Data.svelte](src/Data.svelte) · [transfer.rs](src-tauri/src/transfer.rs) |
| Pemeriksaan otomatis dan build | [CI](.github/workflows/ci.yml) · [Windows](.github/workflows/windows-release.yml) · [Android](.github/workflows/android.yml) |

`npm.cmd run test:node` menjalankan tes logika TypeScript. `npm.cmd run build` memeriksa dan membangun antarmuka. Untuk menjalankan tes Rust tanpa memasang aplikasi, gunakan `cargo test --locked --manifest-path src-tauri/Cargo.toml --lib`.

## Ikut berkontribusi

Baca [cara menguji dan mengirim perubahan](.github/CONTRIBUTING.md) atau [buka issue](https://github.com/zenivish/mas-rudex/issues/new/choose) untuk melaporkan bug. Untuk celah keamanan, ikuti [panduan pelaporan privat](.github/SECURITY.md).

## Lisensi

Kode Mas Rudex menggunakan [lisensi MIT](LICENSE) © 2026 zenivish. Font IBM Plex Sans, Newsreader dan ikon Lucide mengikuti [lisensi masing-masing](public/licenses).

# Uji pengingat Mas Rudex v1.5.0

[Rilis v1.5.0](https://github.com/zenivish/mas-rudex/releases/tag/v1.5.0) dibuat dari commit `361e9f0`. Semua pengujian pengingat memakai data simulasi.

## Paket rilis

| Paket | SHA-256 |
| --- | --- |
| Windows x64 | `6f948ee8c97e930366ffee454692eb4e11441f7ae4015c1fa6af53ed7d59c9b0` |
| Android ARM | `672e1429fcb83ba9517a81840521f55279be9723445e1e80c17578f5b5245e64` |

Installer Windows belum ditandatangani. EXE x64 di dalamnya cocok dengan build lokal setelah memperhitungkan penanda NSIS. Lima simulasi pencopotan lulus. [APK rilis](https://github.com/zenivish/mas-rudex/actions/runs/52200880228) memakai versi 1.5.0 (1005000), ARM64 dan ARMv7, backup otomatis nonaktif dan tanda tangan v2 serta v3 dengan sertifikat yang sama seperti v1.4.1. Hash kedua paket cocok dengan GitHub.

## Alur

Rust membaca kelas dan tugas yang masih aktif dari SQLite. Setiap perubahan data yang berhasil disimpan memicu pemeriksaan ulang. Pengingat yang waktunya sama digabung. Saat aplikasi terbuka, Rust mengirimkan pesan ke Svelte lewat kanal Tauri. Tampilan tidak lagi meminta daftar pengingat setiap lima detik.

- **Windows** menyimpan toast terjadwal menurut waktu UTC. Mas Rudex membandingkan waktu dan isi dengan antrean sistem, lalu mengganti yang berubah. Saat identitas baru belum dikenali, Windows bisa mengembalikan `0x80070490`. Mas Rudex menginisialisasinya melalui pemberitahuan pertama. Izin yang ditolak tetap dihormati.
- **Android** menyimpan waktu dan ringkasan pengingat berikutnya di penyimpanan privat aplikasi. `AlarmManager` memegang satu alarm. Saat dipicu, penerima menampilkan notifikasi, membuang waktu yang telah lewat, lalu mendaftarkan waktu berikutnya. Android bisa menunda alarm tanpa izin tepat waktu. Setelah boot atau pembaruan paket, penerima membaca ulang antrean.

Untuk build Android lokal, jalankan `node scripts/android-reminders.cjs` dari folder utama setelah `npm run tauri -- android init` dan sebelum build. [Workflow Android](../.github/workflows/android.yml) menjalankan langkah ini untuk menyertakan kode Kotlin dan izin pada proyek hasil generasi.

## Hasil

- Windows memakai program uji dengan ID dan pintasan terpisah serta kode penjadwal yang sama. Jadwal uji diganti dan disinkronkan lagi. Setelah proses keluar, riwayat Windows menampilkan satu pengingat yang sesuai dan pemberitahuan aktivasi pertama. Tidak ada duplikat.
- [Build uji Android](https://github.com/zenivish/mas-rudex/actions/runs/52198345016) menghasilkan APK ARM. APK dipasang dengan kunci demo di emulator Android API 37. Tombol uji meminta izin dan menampilkan notifikasi. Pengujian berikutnya memakai izin alarm tepat waktu.
- Dua tugas dijadwalkan pukul 08.07 dan 08.10 WIB. Setelah proses aplikasi dihentikan dari latar belakang, notifikasi pertama muncul. Emulator dimulai ulang dan proses penerima boot dihentikan. Notifikasi kedua muncul tanpa membuka aplikasi. Tidak ada sisa alarm setelah tugas kedua.
- Setelah alarm kedua, `dumpsys meminfo` menunjukkan PSS 22.776 KiB, tanpa Activity atau WebView. Ini pengukuran sesaat di emulator. Belum ada pengukuran baterai harian, uji HP fisik atau uji tidur laptop.
- 41 tes Rust, 7 tes Node, pemeriksaan format, Clippy dan build Svelte lulus. Panel lonceng diuji dengan data tiruan di Edge pada sembilan lebar layar antara 320 dan 1.440 piksel.

## Coba ulang

Buat tugas simulasi dengan tenggat beberapa menit lagi. Atur pengingat tugas pertama ke 0 dan matikan pengingat kedua. Periksa jadwal di ikon lonceng, tutup aplikasi secara normal dan tunggu notifikasi. Ulangi setelah menggeser tenggat atau menandai tugas terkumpul. Pastikan jadwal lama tidak berbunyi. Di Android, **Paksa berhenti** dapat membatalkan alarm sampai aplikasi dibuka kembali.

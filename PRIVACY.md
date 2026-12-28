# Kebijakan privasi Mas Rudex

Mas Rudex untuk Windows dan Android bisa dipakai tanpa akun. Kamu bisa mengelola kuliah tanpa menyalakan AI atau sinkronisasi. Aplikasi tidak mengirim statistik penggunaan, laporan kerusakan atau data kuliah ke pengelola Mas Rudex.

## Data di perangkat

Mas Rudex menyimpan semester, mata kuliah, kontak dosen, jadwal, tugas, pengingat, laporan, template dan riwayat asisten dalam database SQLite. Tema dan susunan dasbor tersimpan di perangkat. Di Windows, database `mas-rudex.sqlite3` dan cadangan lokal berada di `%LOCALAPPDATA%\id.masrudex.desktop\`. Versi pengembangan dan rilis memakai folder yang sama. Secara bawaan, pengguna akun Windows yang sama bisa membaca database.

**Kunci aplikasi** mengenkripsi database SQLite dan cadangan internal dengan AES-256-GCM. Mas Rudex membuka database di memori dan menyimpan hasil perubahan dalam bentuk terenkripsi. Kunci tidak melindungi tampilan yang sedang terbuka, notifikasi sistem, profil AI, atau salinan di luar aplikasi. Jika ada cadangan lama yang gagal dienkripsi, aplikasi menampilkan peringatan. Mematikan kunci akan mengembalikan database dan cadangan internal ke bentuk tanpa enkripsi.

Saat kamu memilih berkas, aplikasi membacanya di perangkat. Pembacaan teks PDF dan DOCX serta OCR bawaan Windows berlangsung secara lokal. Pengingat Windows bisa menampilkan isi agenda di notifikasi sistem. Atur pratinjau notifikasi di Windows jika orang lain bisa melihat layarmu.

## Kapan data dikirim?

**Sinkronisasi Wi-Fi.** Saat kamu membuat QR, laptop membuka koneksi masuk di alamat jaringan yang kamu pilih. Ponsel memakai kamera untuk membaca kode atau kamu bisa memasukkannya sendiri. Kode memuat alamat koneksi dan rahasia sesi. Gunakan dalam dua menit dan jangan bagikan. Saat kamu memulai transfer, aplikasi mengirim salinan data akademik, termasuk laporan dan riwayat asisten, langsung ke perangkat pasangan melalui koneksi terenkripsi. Penerima perlu mengonfirmasi sebelum data lama diganti. Profil AI dan kunci API tidak ikut.

**Model lokal.** Tombol deteksi meminta daftar model dari [Ollama](https://ollama.com/privacy) dan [LM Studio](https://lmstudio.ai/app-privacy) di `127.0.0.1` pada port 11434 dan 1234, serta port lokal lain yang tersimpan di profilmu. Server lokal menerima permintaan yang kamu kirim dan bisa meneruskannya ke internet jika model atau pengaturannya memakai layanan cloud.

**AI cloud.** Pilih sendiri penyedia dan model di Pengaturan AI. Saat kamu meminta daftar model atau menguji koneksi, aplikasi memakai kunci API untuk menghubungi penyedia. Uji mengirim pesan singkat tanpa data kuliah. Penyedia juga bisa melihat alamat IP koneksi. Saat kamu meminta analisis atau bantuan, periksa tujuan dan isi **Data yang dikirim** terlebih dahulu.

- Untuk impor, permintaan bisa memuat teks, gambar dari sumber yang dipilih dan tanggal acuan.
- Untuk belajar dan menulis laporan, permintaan bisa memuat pertanyaan, konteks tugas, materi, teks template, isi laporan atau tanya jawab terakhir sesuai pilihanmu.

Hapus informasi pribadi yang tidak diperlukan sebelum mengirim. Menutup dialog atau menghapus riwayat lokal tidak menarik kembali permintaan yang sudah diterima. Periksa ketentuan penyimpanan dan penghapusan data di [OpenAI](https://openai.com/policies/privacy-policy/), [Google](https://policies.google.com/privacy) dan [ketentuan Gemini API](https://ai.google.dev/gemini-api/terms), [Groq](https://groq.com/privacy-policy) atau [OpenRouter](https://openrouter.ai/privacy). OpenRouter dapat meneruskan permintaan ke penyedia model yang menjalankannya.

Di Windows, `ai-profile.bin` menyimpan profil dan kunci dengan perlindungan akun Windows saat ini. Di Android, profil hanya bertahan selama proses aplikasi berjalan. Pilih **Pengaturan AI → Hapus profil** untuk memutus koneksi. Cabut kunci lewat dasbor penyedia jika perlu.

## Unduhan, instalasi dan pencopotan

[GitHub](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement) melayani unduhan dan laporan masalah. Installer Windows memasang program untuk pengguna saat ini, mendaftarkan aplikasi untuk pencopotan dan dapat membuat pintasan. Jika WebView2 belum tersedia, installer bisa mengunduh dan memasangnya dari [Microsoft](https://www.microsoft.com/en-us/privacy/privacystatement). Windows dan Android mengelola izin, notifikasi dan pencadangan sistem sesuai pengaturan perangkatmu.

Untuk mencopot di Windows, tutup aplikasi lalu pilih **Pengaturan → Aplikasi → Aplikasi terinstal → Mas Rudex → Copot pemasangan**. Pilih opsi penghapusan data jika ingin membersihkan data aplikasi juga. Di Android, gunakan pengaturan aplikasi untuk menghapus penyimpanan atau mencopot Mas Rudex.

## Cadangan dan penghapusan

Data lokal bertahan sampai kamu menghapus atau menggantinya. **Hapus riwayat** membersihkan percakapan tugas dari database aktif. Aplikasi bisa menyimpan satu cadangan manual dan salinan sebelum pemulihan atau penghapusan terakhir. Setiap salinan bisa berisi data yang sudah kamu hapus dari agenda.

Ekspor baru memakai kata sandi tersendiri. File JSON dari versi lama tetap tidak terenkripsi sampai kamu menggantinya dengan ekspor baru. Simpan file dan kata sandinya di tempat terpisah. Untuk membersihkan semua salinan, periksa juga folder Unduhan, dokumen ekspor, perangkat pasangan, layanan pencadangan dan penyedia AI. [Panduan data](docs/PANDUAN.md#cadangan-dan-pindah-laptop) menjelaskan cara memindahkan dan memulihkan cadangan.

Untuk pertanyaan umum, [hubungi pengelola](https://github.com/zenivish/mas-rudex/issues). Jika menyangkut kebocoran data, gunakan [laporan privat](.github/SECURITY.md). Jangan lampirkan kunci, kode QR, cadangan atau data kuliah asli.

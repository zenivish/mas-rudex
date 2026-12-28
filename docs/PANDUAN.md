# Panduan Mas Rudex

[Beranda](../README.md) · [Unduhan v1.6.0](https://github.com/zenivish/mas-rudex/releases/tag/v1.6.0) · [Pasang atau perbarui](#pasang-atau-perbarui) · [Bantuan](#bantuan)

- **Mulai** · [Mulai mengatur kuliah](#mulai-mengatur-kuliah) · [Coba jadwal pertamamu](#coba-jadwal-pertamamu) · [Impor jadwal dan kalender](#impor-jadwal-dan-kalender) · [Agenda harian dan navigasi](#agenda-harian-dan-navigasi) · [Atur dasbor dan ukuran teks](#atur-dasbor-dan-ukuran-teks)
- **Tugas dan pengingat** · [Agenda harian](#agenda-harian) · [Estimasi dan Smart Priority](#estimasi-dan-smart-priority) · [Dari draf sampai terkumpul](#dari-draf-sampai-terkumpul) · [Notifikasi saat aplikasi ditutup](#notifikasi-saat-aplikasi-ditutup) · [Menulis laporan](#menulis-laporan) · [Belajar dari tugasmu](#belajar-dari-tugasmu)
- **AI opsional** · [Menghubungkan AI](#menghubungkan-ai) · [Agen akademik](#agen-akademik)
- **Data dan privasi** · [Kunci aplikasi](#kunci-aplikasi) · [Cadangan dan pindah laptop](#cadangan-dan-pindah-laptop) · [Sinkronisasi lokal lewat Wi-Fi](#sinkronisasi-lokal-lewat-wi-fi) · [Menghapus mata kuliah atau semester](#menghapus-mata-kuliah-atau-semester) · [Di mana data disimpan?](#di-mana-data-disimpan) · [Alur penyimpanan](#alur-penyimpanan)

## Pasang atau perbarui

**Jika sudah punya data**, buka **Pengaturan → Data dan cadangan → Ekspor terenkripsi**. Pada versi lama, pilih **Ekspor JSON** jika tersedia. Simpan file di tempat aman dan tutup aplikasi sebelum memperbarui. Jangan jalankan versi lama setelah mengaktifkan kunci aplikasi.

1. Buka [rilis resmi](https://github.com/zenivish/mas-rudex/releases/latest). Di bagian **Assets**, pilih file yang sesuai dengan perangkatmu. Arsip **Source code** berisi kode untuk pengembang.
2. **Windows x64** — Unduh file yang berakhiran `-Setup.exe`. Installer v1.6.0 belum ditandatangani. Periksa hash sebelum menjalankannya, lalu ikuti petunjuk pemasangan.
3. **Android ARM64 atau ARMv7** — Buka file `.apk` dari Unduhan. Jika Android meminta izin pemasangan, beri izin hanya untuk aplikasi yang membuka file itu, lalu cabut kembali setelah selesai. Saat memperbarui, pilih pembaruan tanpa mencopot versi lama.
4. Buka **Mas Rudex**. Kalau ini pemasangan pertama, lanjut ke [pengaturan semester](#mulai-mengatur-kuliah). Kalau baru memperbarui, periksa jadwal dan tugas sebelum membuat cadangan baru.

### Periksa unduhan di Windows

Buka PowerShell di folder unduhan. Jalankan perintah untuk paket yang kamu unduh. Sesuaikan nama file jika versinya berbeda.

```powershell
Get-FileHash .\Mas-Rudex-1.6.0-Setup.exe -Algorithm SHA256
Get-FileHash .\Mas-Rudex-1.6.0.apk -Algorithm SHA256
```

Bandingkan kolom **Hash** dengan baris nama file yang sama di [SHA256SUMS.txt untuk v1.6.0](https://github.com/zenivish/mas-rudex/releases/download/v1.6.0/SHA256SUMS.txt). Huruf besar dan kecil tidak berpengaruh. Jika berbeda, jangan jalankan file itu. Unduh ulang dari halaman rilis.

## Mulai mengatur kuliah

Di **Hari ini**, ikuti panduan awal untuk membuat semester, menambahkan mata kuliah, dan menjadwalkan pertemuan. Pilih **Lewati** kalau ingin langsung mencatat tugas. Panduan bisa dibuka lagi selama pengaturan belum lengkap. Kalau kamu sudah punya file dari laptop lain, pilih **Punya cadangan?** lalu **Impor JSON**.

| Pintasan | Fungsi |
| --- | --- |
| Ctrl + N | Buka formulir tugas baru |
| Ctrl + K | Cari tugas dan menu. |
| Ctrl + Shift + D | Buka menu Data |
| Esc | Tutup dialog atau batalkan tindakan |

Pintasan berlaku di jendela Mas Rudex. Tutup dialog yang terbuka sebelum memakai pintasan lain.

## Coba jadwal pertamamu

1. Simpan semester pertama dan pilih **Buka jadwal**. Kalau sudah ada semester aktif, pilih **Jadwal**.
2. Tambahkan dosen dan ruangan jika sudah diketahui. Keduanya bisa dipakai lintas semester. Buka **Mata kuliah** dan tambahkan kelas. Pengajar bisa dipilih lebih dari satu.
3. Buka **Jadwal** lalu pilih **Tambah pertemuan**. Isi tanggal pertama, pilih jam sesuai zona kampus, dan centang **Ulangi setiap minggu** bila perlu. Periksa jumlah pertemuan sebelum menyimpan. Maksimum 53 pertemuan per seri.
4. Pilih **Edit** untuk memindahkan satu pertemuan. **Batalkan** mempertahankan riwayat dan **Pulihkan** mengaktifkan kelas itu lagi. Jika waktu bertabrakan, periksa peringatannya sebelum memilih **Tetap simpan**.
5. Setelah jadwal tersimpan, rentang semester harus mencakup semua tanggal kelas, termasuk tanggal asal. Zona kampus terkunci agar jam kelas tetap konsisten.

## Impor jadwal dan kalender

Buka **Agen AI → Impor jadwal atau kalender**. Pintasan **Dibantu AI** dan **Impor kalender** membuka pemeriksaan yang sama. Kamu bisa memulainya sebelum punya semester atau profil AI.

Pilih PDF jadwal. Untuk tabel aSc yang dikenali, Mas Rudex mencocokkan jam, ruang dan nama dosen di perangkat. Kalau ada banyak kelas, cari kelasmu. Di pratinjau, klik **Tambahkan PDF jadwal atau kalender**, pilih kalender dan semester, lalu cek tanggal kuliah, UTS, UAS dan libur. Windows bisa membaca hasil pindai dengan OCR bawaan. Jika format belum terbaca, isi tanggal dan kegiatan sendiri atau gunakan model yang mendukung gambar. Periksa ulang hasil OCR, terutama tanggal yang dihitung dari jumlah minggu.

Saat mengimpor revisi, cocokkan semester, nama mata kuliah dan kelas. Bandingkan jadwal lama lalu pilih pertemuan yang ingin direvisi. Kamu juga bisa memakai **Koreksi lewat chat** untuk meminta perubahan pada satu baris draf. Tombol ini mengirim pesan, semester, nama mata kuliah, hari, jam dan ruang draf ke model pilihanmu.

Untuk file lain, ikuti langkah berikut. Kamu juga bisa menempelkan pesan dosen. Gunakan **Catat tugas** untuk tetap mengetik manual.

1. Pilih satu PDF, PNG, JPG, WebP, TXT, CSV atau TSV. Jika kolom tabel PDF bercampur, gunakan **Baca sebagai gambar** dengan model yang mendukung gambar. Sesuaikan tanggal acuan dengan tanggal pesan dosen untuk kata seperti “besok”.
2. Periksa tujuan pengiriman dan sumber, lalu klik **Analisis dengan AI**. Bandingkan hasilnya dengan **Lihat sumber**. Periksa nama mata kuliah, kelas, dosen, ruangan, waktu kuliah, pengulangan, tugas, ketentuan dan tenggat. AI bisa melewatkan baris atau menggabungkan dua kelas. Tambahkan atau hapus bagian sesuai kebutuhan.
3. Pilih semester aktif, perbarui tanggalnya secara eksplisit, atau buat semester baru. Jika hanya tahu durasinya, isi tanggal mulai dan gunakan tombol hitung akhir. Untuk semester 16 minggu mulai 1 Maret 2027, tanggal akhirnya 20 Juni. Jadwal mingguan baru melewati tanggal bertanda libur. UTS dan UAS tetap menampilkan jadwal reguler. Menambahkan atau menghapus kegiatan tidak mengubah pertemuan yang sudah tersimpan.
4. Klik **Simpan catatan**. Mas Rudex memeriksa bentrok dan melewati tugas atau jadwal yang sama. Jika ada kesalahan, perbaiki di pratinjau. Semester baru menjadi rencana jika sudah ada semester aktif. Untuk tugas tanpa mata kuliah, kosongkan tenggat agar bisa disimpan sebagai draf.

Ukuran maksimal setiap file 12 MiB. Pencarian lokal memeriksa hingga 200 halaman PDF. Untuk PDF lebih dari 30 halaman, pilih satu halaman sebelum analisis. Satu permintaan ekstraksi ke AI memuat maksimal empat gambar dan 16.000 karakter teks.

## Agenda harian dan navigasi

- Pilih tanggal di baris mingguan atau gunakan tombol panah untuk melihat jadwal dan tenggat pada hari itu. Klik **Hari ini** untuk kembali.
- Tekan **Ctrl + K** untuk membuka menu atau mencari tugas lewat judul dan nama mata kuliah. Gunakan ↑ dan ↓, lalu Enter.
- Di **Tugas**, pilih judul untuk melihat ketentuan, mencentang langkah, membuka laporan atau menanyakan materi ke asisten. Ikon pensil membuka formulir lengkap.
- Gunakan tombol panah ganda untuk meringkas navigasi. Pada layar sempit, buka **Menu** di bawah atau tekan **+** untuk memilih pencatatan manual atau dengan AI. Versi ini berjalan di Windows x64.

## Atur dasbor dan ukuran teks

Di **Hari ini**, tekan ikon pengaturan di samping judul. Pilih bagian yang ingin ditampilkan, atur urutannya, lalu tekan **Simpan**. Untuk mengubah ukuran teks, buka **Pengaturan → Tema** dan tekan **A−** atau **A+**. Ukuran berubah langsung dari 90% sampai 125% dan tersimpan di perangkat itu.

## Agenda harian

- **Hari ini** menampilkan kelas yang sedang berlangsung, kelas berikutnya, tugas terlambat, tenggat terdekat, serta draf. Tiap bagian tugas menampilkan hingga lima judul. Buka **Semua tugas** untuk sisanya.
- **Kalender** menandai tanggal yang memuat kelas, ujian, atau tenggat. Pilih tanggal untuk melihat isinya. Klik judul tugas untuk melihat detail.
- Di **Semester**, pilih **Arsipkan** untuk melihat jumlah tugas yang belum dikumpulkan sebelum mengonfirmasi. Agenda dan pengingat semester itu berhenti. Pilih **Aktifkan kembali** untuk melihat datanya lagi. Semester yang sebelumnya aktif berubah menjadi rencana.
- Klik ikon lonceng untuk mengatur semua pengingat. Bawaannya 15 menit sebelum kelas serta 1.440 dan 60 menit sebelum tenggat. Hilangkan centang untuk mematikan salah satu. Angka 0 berarti tepat saat kelas dimulai atau tugas jatuh tempo.

## Estimasi dan Smart Priority

Isi **Estimasi total (menit)** saat membuat atau mengedit tugas. Untuk tugas 120 menit dengan tiga langkah yang sama beratnya, satu centang menyisakan 80 menit. Tanpa langkah, estimasi tetap utuh. Kolom ini boleh dikosongkan.

Aktifkan **Smart Priority** di tab Aktif halaman Tugas. Rust mendahulukan tugas terlambat, lalu menghitung waktu menuju tenggat dikurangi waktu kuliah dan sisa pekerjaan. Prioritas tinggi menaikkan urutan. Fitur ini bekerja tanpa koneksi AI.

## Dari draf sampai terkumpul

1. Pilih **Catat tugas**, tulis judul, lalu tekan **Simpan draf**. Draf tanpa mata kuliah tetap terlihat ketika kamu berganti semester.
2. Buat semester dan mata kuliah. Buka draf, klik ikon pensil, pilih kelas dan isi tenggat kalau jamnya sudah pasti. Kalau dosen baru memberi tanggal, catat tanggal itu di **Ketentuan** dulu.
3. Tambah langkah di **Checklist**. Untuk tugas kelompok, buka **Prioritas, jenis, tautan dan catatan**. Tekan **Simpan tugas**. Cari judul atau gunakan filter untuk menemukan tugas itu lagi.
4. Setelah mengirim file ke dosen, klik lingkaran di samping tugas untuk memindahkannya ke **Selesai**. Ini hanya mengubah catatan lokal. Klik lingkaran lagi di tab **Selesai** untuk mengembalikannya ke **Belum dimulai**. Checklist tetap tersimpan.
5. Halaman Tugas menampilkan tenggat terdekat lebih dulu. Label **Terlambat** hanya muncul pada tugas aktif yang melewati tenggat.

Di **Pengaturan → Tema**, pilih mode terang atau gelap, warna aksen dan apakah ilustrasi kampus ditampilkan. Perubahan tersimpan di penyimpanan lokal tampilan aplikasi. **Atur ulang** mengembalikan tema gelap hitam putih.

## Notifikasi saat aplikasi ditutup

Mulai **v1.5.0**, jadwal diserahkan ke sistem operasi. Buka **ikon lonceng → Uji notifikasi**. Setelah menyimpan tugas atau kelas, periksa jumlah waktu pengingat yang terjadwal. Beberapa pengingat pada menit yang sama bisa muncul sebagai satu notifikasi. Mengubah tenggat atau mengumpulkan tugas juga memperbarui jadwal.

- **Windows** — gunakan versi terpasang dengan pintasan menu Mulai. Izinkan notifikasi Mas Rudex di pengaturan Windows. Mas Rudex mendaftarkan hingga 4.096 waktu terdekat. Jika jumlahnya lebih banyak, buka aplikasi lagi untuk mengisi sisa jadwal.
- **Android** — ketuk **Uji notifikasi** dan izinkan notifikasi. Jika tersedia, buka **Izin alarm** untuk mengizinkan alarm tepat waktu. Tanpa izin itu, Android bisa menunda pengingat. Mas Rudex hanya mendaftarkan alarm terdekat. Saat alarm berbunyi, perangkat menjadwalkan yang berikutnya. Setelah ponsel dimulai ulang, buka kunci layar supaya jadwal bisa dipulihkan.
- **Batas sistem** — menutup aplikasi secara normal tetap membiarkan jadwal aktif. Setelah memilih **Paksa berhenti** di Android atau mencabut izin alarm, buka kembali Mas Rudex dan periksa izin. Mode Jangan Ganggu, penghemat baterai, perangkat mati atau laptop tertidur dapat menunda atau menyembunyikan notifikasi.

Judul tugas, kelas atau ruangan bisa terlihat pada notifikasi sistem. Sesuaikan pratinjau layar kunci jika perlu. Ringkasan di **Hari ini** menghitung waktu pengingat saat aplikasi tidak aktif, termasuk yang mungkin sudah ditampilkan sistem. Di v1.4.1, pengingat masih memerlukan aplikasi terbuka atau diminimalkan.

## Menulis laporan

Di **Tugas**, buka tugas atau draf yang sudah tersimpan, lalu pilih **Buka laporan**. Setiap tugas memiliki satu laporan lokal. Kamu bisa menulis dan mengekspor tanpa profil AI.

1. Mulai dari halaman A4 atau pilih **Pilih DOCX atau PDF**. Nama file dan salinan DOCX disimpan bersama isian. Mengganti template mengganti isi editor. Simpan atau ekspor salinan lama terlebih dahulu.
2. Pilih bagian dengan daftar atau tombol panah. Pada template bertanda, isi `{{judul}}`, `{{Nama}}`, `{{NIM}}` dan `{{isi}}`. Satu isian bisa dipakai berulang dalam paragraf dan tabel. Huruf besar dan kecil dibedakan. Template tanpa penanda dapat disunting per paragraf teks. PDF hanya menyumbang teks. Untuk laporan A4, awali baris dengan `# ` agar menjadi subjudul tebal di Word.
3. **Bantuan AI** bersifat opsional. Blok satu kalimat dan klik **Gunakan teks terpilih**, atau kerjakan bagian aktif. Klik **Susun draf** atau **Perbaiki teks**. Periksa instruksi, konteks dan tujuan pengiriman. Hanya **Minta usulan** yang mengirim permintaan penulisan. Sunting jawaban, pilih **Terapkan** atau **Abaikan**, dan periksa sendiri setiap klaim. Gunakan **Urungkan usulan** segera setelah menerapkan jika perlu.
4. **Baca** menampilkan isian untuk ditinjau. Pilih **Simpan laporan** sebelum menutup editor. **Ekspor DOCX** menyimpan perubahan dan membuat file baru di Unduhan. Buka di Word untuk memeriksa tata letak akhir. Menghapus laporan tidak menghapus tugas. Menghapus tugas juga menghapus laporan.

Gunakan DOCX tepercaya maksimal 4 MiB. Header, footer dan elemen di luar isi utama tidak menyediakan isian. Komentar dan metadata template dapat tetap ada di hasil ekspor. Periksa sebelum membagikan file.

## Belajar dari tugasmu

Buka **Tugas**, pilih tugas atau draf yang sudah disimpan, lalu klik **Asisten belajar**. Jika belum ada profil, pilih **Atur AI**, uji model, lalu buka kembali asisten.

1. Tulis pertanyaan atau pilih **Pahami tugas**, **Kerangka laporan**, **Jelaskan materi**, atau **Buat checklist**. Kamu bisa mengganti pertanyaan sebelum mengirim.
2. Jika dosen memberi template, pilih **Template PDF / DOCX**. Aplikasi membaca teks di laptop. Periksa isi yang akan dikirim dan sisakan bagian yang relevan. Untuk dokumen pindai, tempel teksnya sendiri.
3. Tekan **Kirim**. Asisten memakai judul, mata kuliah dan ketentuan yang tampil di konteks. Template hanya ikut sekali. Aktifkan **Sertakan tanya jawab terakhir** untuk pertanyaan lanjutan. Jawaban bisa keliru, jadi cocokkan dengan materi dosen.
4. Untuk checklist, sunting usulan satu langkah per baris. Klik **Tambahkan ke checklist**, **Kembali**, lalu **Simpan tugas** atau **Simpan draf**. Langkah yang sama dilewati.

Riwayat tersimpan per tugas di SQLite dan ikut dalam cadangan. **Hapus riwayat** hanya menghapus percakapan tugas tersebut dari database aktif. Menghapus tugas juga menghapus riwayatnya. Salinan terdahulu dan data yang telah diterima penyedia tetap terpisah.

## Menghubungkan AI

Profil AI awal kosong. Kamu bisa mencatat secara manual tanpa penyedia. Jika ingin memakai AI, hubungkan satu profil di perangkat.

1. Buka **Pengaturan AI → Lokal → Deteksi AI lokal**. Kalau sudah punya profil, pilih **Ganti penyedia atau model** dulu. Mas Rudex meminta daftar model di perangkat ini, pada port 11434 untuk Ollama dan 1234 untuk LM Studio. Deteksi berlangsung saat kamu menekan tombol. Layanan harus sudah berjalan. Aplikasi yang hanya terpasang, file model dan perangkat lain di Wi-Fi tidak diperiksa.
2. Tekan nama penyedia dan pilih model chat. Jika port berbeda, isi port sendiri lalu pilih **Ambil daftar model**. Untuk cloud, buka tab **Cloud**, pilih penyedia dan masukkan kunci API pribadimu. Kamu juga bisa mengetik ID model.
3. Pilih **Lanjut**, periksa nama penyedia dan ID model, lalu tekan **Uji dan simpan**. Aplikasi mengirim satu pesan pendek, “Balas OK.” Uji memakai batas 256 token keluaran dan waktu tunggu 60 detik. Profil baru disimpan setelah ada jawaban teks. Jika gagal, profil sebelumnya tetap ada.

| Penyedia | Panduan koneksi |
| --- | --- |
| [Ollama](https://docs.ollama.com/api/openai-compatibility) | Jalankan Ollama. Port bawaan 11434. Pilih model yang sudah terunduh untuk penggunaan offline. |
| [LM Studio](https://lmstudio.ai/docs/developer/openai-compat) | Muat model chat dan aktifkan server di tab Developer. Port bawaan 1234. |
| [OpenAI](https://platform.openai.com/docs/api-reference/chat/create) | Buat [kunci API](https://platform.openai.com/api-keys). |
| [Gemini](https://ai.google.dev/gemini-api/docs/openai) | Buat kunci di [Google AI Studio](https://aistudio.google.com/apikey). |
| [Groq](https://console.groq.com/docs/openai) | Buat kunci di [Groq Console](https://console.groq.com/keys). |
| [OpenRouter](https://openrouter.ai/docs/api/reference/overview) | Buat kunci di [pengaturan OpenRouter](https://openrouter.ai/keys). |

**Privasi dan biaya.** Memilih file hanya membacanya di perangkat. Saat kamu meminta analisis, aplikasi mengirim teks, gambar dan tanggal acuan ke penyedia yang ditampilkan. File asli tidak disalin ke database. Menutup dialog tidak menarik kembali permintaan yang sudah dikirim. Pengambilan daftar model dan pengujian koneksi tidak menyertakan data kuliah. Koneksi lokal memakai `127.0.0.1` tanpa token. Server lokal bisa meneruskan permintaan jika kamu memilih model cloud. Untuk cloud, periksa kuota dan tarif penyedia sebelum menguji. Mas Rudex tidak menyediakan saldo atau kunci bersama.

Di Windows, profil dan kunci disimpan bersama di `ai-profile.bin` dengan [perlindungan untuk pengguna Windows saat ini](https://learn.microsoft.com/en-us/windows/win32/seccng/protection-descriptors). Profil berada di luar SQLite, cadangan dan ekspor. Setelah pindah laptop, atur AI kembali. Hindari membagikan file profil atau tangkapan layar yang memuat kunci.

**Mengganti koneksi.** Buka **Pengaturan AI → Ganti penyedia atau model**. Masukkan kembali kunci saat mengganti model cloud. **Uji ulang** memeriksa profil tersimpan. **Hapus profil** menghapus konfigurasi di perangkat. Untuk mencabut kunci API, gunakan dasbor penyedia.

## Agen akademik

Pilih **Agen AI** di navigasi samping atau bawah. Percakapan memakai satu halaman penuh. Tekan Enter untuk mengirim dan Shift + Enter untuk baris baru di laptop. Tiga saran tugas teratas dihitung di perangkat. Untuk bertanya tentang jadwal, meminta rencana belajar atau mengusulkan perubahan, hubungkan penyedia AI pilihanmu.

1. Tulis pertanyaan, misalnya “Besok aku kuliah di mana?” atau “Jadwalkan ulang tenggat laporan linked list ke Jumat pukul 18.00”.
2. Buka **Data yang dikirim**. Agen memilih konteks sesuai pertanyaan. Periksa pratinjau, lalu matikan tugas atau jadwal bila perlu. Untuk mencari tugas berdasarkan pengajar, centang **Nama dosen**. Agen tidak menyertakan kontak, isi laporan atau riwayat asisten dalam ringkasan.
3. Periksa tujuan, lalu klik **Kirim ke agen**. Secara bawaan, setiap pertanyaan berdiri sendiri. Aktifkan **Tanya jawab terakhir** untuk menyertakan pertanyaan sebelumnya dan maksimal 1.500 karakter jawabannya. Halaman menampilkan hingga 40 giliran percakapan selama sesi. **Percakapan baru** mengosongkannya. Periksa kembali jawaban AI, terutama tanggal dan jam.
4. Agen bisa mengusulkan tugas, tenggat, semester, mata kuliah, dosen, ruang, pertemuan atau kegiatan kalender. Untuk memindahkan kelas, sebutkan tanggal asal dan apakah perubahan berlaku sekali atau untuk seluruh seri. Periksa cakupan sebelum menyetujui. Mengganti nama ruang atau dosen memengaruhi semua semester yang memakainya.

### Menyusun rencana di Windows

1. Aktifkan semester dan [hubungkan AI](#menghubungkan-ai). Di **Agen AI**, pilih **Rencana**.
2. Coba tulis “Cari waktu kosong besok untuk belajar satu jam dan buat tugas rangkuman Basis Data.” Sertakan jadwal kelas jika ingin agen memeriksa waktu kosong. Agen memeriksa kelas dan kalender antara pukul 08.00 dan 20.00. Periksa sendiri kegiatan yang belum tercatat.
3. Buka **Data yang dikirim**, lalu pilih **Kirim ke agen**. Jika memakai layanan cloud, periksa setiap permintaan sebelum mengizinkan pengiriman.
4. Periksa judul, mata kuliah, dan tanggal pada pratinjau. Satu rencana bisa memuat sampai 10 langkah. Pilih **Terapkan** beserta jumlah langkah jika sudah sesuai. Saran jam belajar saja tidak membuat kegiatan di kalender.
5. Jika keliru, pilih **Batalkan rencana terakhir** sebelum meninggalkan halaman atau memulai percakapan baru. Entri baru yang belum diedit akan dihapus saat rencana dibatalkan.

## Kunci aplikasi

1. Tutup versi lain Mas Rudex. Buka **Data dan cadangan → Ekspor terenkripsi** dan simpan satu salinan di luar perangkat. Pastikan file bisa dibuka lewat **Impor JSON**, periksa ringkasannya lalu pilih **Batal**.
2. Pilih **Aktifkan kunci**. Masukkan kata sandi aplikasi minimal 12 karakter, ulangi, lalu pilih **Simpan**. Pakai kata sandi yang berbeda dari kata sandi ekspor. Simpan keduanya di pengelola kata sandi.
3. Pilih **Kunci sekarang** saat meninggalkan perangkat. Mas Rudex juga meminta kata sandi saat dibuka lagi, setelah aplikasi disembunyikan, atau setelah sekitar 5 menit tanpa aktivitas.

Kunci melindungi database dan cadangan internal. Versi lama tidak bisa membuka database terkunci. Periksa peringatan bila ada cadangan lama yang gagal dienkripsi. Mode terkunci memuat database di memori dengan batas 128 MiB. Pengingat yang sudah dijadwalkan di sistem tetap bisa muncul. Aplikasi menyegarkan jadwal saat kunci dibuka.

**Ubah kata sandi** dan **Matikan kunci** memerlukan kata sandi aplikasi saat ini. Mematikan kunci membuat database dan cadangan internal bisa dibaca tanpa kata sandi. File ekspor tetap memakai kata sandi saat file dibuat.

**Kalau lupa kata sandi aplikasi**, data terkunci tidak bisa dipulihkan lewat pengelola Mas Rudex. Gunakan ekspor yang kata sandinya masih kamu simpan di instalasi baru atau perangkat lain. Jangan hapus data lama sebelum memeriksa hasil pemulihan.

## Cadangan dan pindah laptop

Buka **Pengaturan → Data dan cadangan** atau gunakan Ctrl + Shift + D. Mas Rudex menyalin semua semester, termasuk arsip, mata kuliah, dosen, ruangan, jadwal, kegiatan kalender, tugas beserta checklist, pengingat, riwayat asisten, serta laporan dan template DOCX yang disimpan. Tema tersimpan di perangkat masing-masing.

- **Cadangkan** menyimpan satu salinan manual di perangkat ini. **Perbarui** mengganti salinan manual setelah konfirmasi. Untuk memakainya, pilih **Pulihkan**.
- **Ekspor terenkripsi** menyimpan file JSON baru dengan kata sandi minimal 12 karakter. Di Windows, buka folder Unduhan. Di Android, pilih lokasi penyimpanan. Tanpa kata sandi ekspor, file tidak bisa dipulihkan. File JSON lama tetap tidak terenkripsi.
- **Impor JSON** membaca ekspor terenkripsi hingga 45 MiB dan JSON lama tanpa kata sandi. Isi cadangan dibatasi 32 MiB dengan format `mas-rudex/1` sampai `mas-rudex/5`. Masukkan kata sandi ekspor bila diminta. Pilih file, periksa waktu pembuatan, semester aktif dan jumlah data, lalu pilih **Batal** atau **Ganti data dan pulihkan**. Untuk pemindahan, pindahkan file ekspor secara manual ke laptop tujuan.

**Pemulihan mengganti seluruh data kuliah di perangkat tujuan.** Perubahan dari dua perangkat tidak digabung. Sebelum menyelesaikan pemulihan, aplikasi menyimpan salinan otomatis dari data lama. Jika salah pilih file, segera buka **Data → Sebelum pemulihan terakhir → Buka salinan**. Salinan otomatis diganti pada pemulihan berikutnya. Jika punya data penting di kedua laptop, ekspor dari keduanya dahulu.

**Belum memiliki menu ekspor?** Tutup aplikasi dan salin `%LOCALAPPDATA%\id.masrudex.desktop\mas-rudex.sqlite3` ke folder cadangan sebelum menjalankan versi baru, termasuk lewat mode pengembangan. Aplikasi akan memperbarui struktur data. Versi lama mungkin tidak bisa membukanya lagi.

## Sinkronisasi lokal lewat Wi-Fi

Mas Rudex bisa menyalin data dari laptop ke HP atau sebaliknya tanpa akun dan tanpa server internet. Pilih **satu sumber** setiap kali menyinkronkan. Kalau dua perangkat sama-sama diubah, ekspor keduanya lebih dulu. Data tidak digabung otomatis.

1. Hubungkan kedua perangkat ke Wi-Fi pribadi yang sama. Buka **Pengaturan → Data dan cadangan → Sinkronisasi Wi-Fi** di Windows dan **Menu → Data dan cadangan → Sinkronisasi Wi-Fi** di HP.
2. Pilih **Kirim** pada perangkat dengan data terbaru dan **Terima** pada perangkat tujuan. Laptop selalu menampilkan QR, termasuk saat menerima dari HP.
3. Pilih alamat IPv4 Wi-Fi laptop, lalu buat QR. Pindai lewat aplikasi di HP dalam dua menit. Jika kamera tidak tersedia, pilih **Lihat kode untuk disalin** di laptop dan **Masukkan kode manual** di HP. Jaga kerahasiaan QR dan kodenya. Pindai hanya dari perangkat sendiri.
4. Periksa alamat di HP. Tekan **Kirim salinan** atau **Terima salinan**. Biarkan aplikasi terbuka sampai selesai.
5. Di penerima, periksa ringkasan lalu pilih **Ganti data dan pulihkan**. Tombol ini mengganti **seluruh data akademik**. Batal mempertahankan data lama. Untuk mengembalikan keadaan sebelumnya, buka **Data dan cadangan → Sebelum pemulihan terakhir**.

Salinan maksimal 32 MiB dan mencakup seluruh semester, kontak dosen, kelas, tugas, pengingat, riwayat belajar per tugas, laporan dan template. Profil AI, kunci, tema dan chat agen umum tetap di perangkat asal. Aplikasi membuka koneksi sementara hanya saat diminta. Jika gagal, periksa izin jaringan, alamat laptop dan apakah Wi-Fi mengizinkan komunikasi antarperangkat. Jangan buka port router ke internet.

**Android.** Gunakan APK rilis dari repositori ini. Izin kamera dipakai untuk membaca QR. Profil AI Android berada di memori selama proses aplikasi berjalan. Setelah proses berhenti, sambungkan lagi bila perlu. Model lokal di 127.0.0.1 harus berjalan di HP itu sendiri. Lihat [izin pengingat](#notifikasi-saat-aplikasi-ditutup). Gunakan pemilih file Android saat mengekspor laporan dan cadangan.

## Menghapus mata kuliah atau semester

Buka **Mata kuliah** atau **Semester**, pilih **Hapus** di baris yang sesuai, lalu periksa dampaknya. Pertemuan yang sudah dibatalkan ikut terhapus. Data dosen dan ruangan tetap tersedia. Gunakan **Arsipkan** jika kamu ingin mempertahankan riwayat semester.

- Secara bawaan tugas berubah menjadi draf tanpa kelas, tenggat atau status pengumpulan. Checklist, estimasi, riwayat asisten dan laporan tetap tersimpan.
- Jika centang simpan draf dilepas, seluruh tugas dalam pilihan beserta isinya ikut dihapus. Menghapus semester aktif tidak otomatis mengaktifkan semester lain.
- Sebelum menghapus, aplikasi menyimpan satu cadangan lokal. Penghapusan dibatalkan jika pembuatan cadangan gagal, termasuk jika melebihi batas 32 MiB. Untuk memulihkan **seluruh data** ke kondisi sebelum penghapusan terakhir, buka **Data dan cadangan → Buka salinan penghapusan**. Ekspor dahulu bila ingin menyimpan perubahan yang lebih baru.

## Di mana data disimpan?

Basis data Windows ada di `%LOCALAPPDATA%\id.masrudex.desktop\mas-rudex.sqlite3`. Folder yang sama menyimpan satu cadangan manual `cadangan.json` serta dua salinan otomatis `sebelum-pemulihan.json` dan `sebelum-penghapusan.json` setelah fitur tersebut digunakan. Versi pengembangan dan versi rilis dengan ID aplikasi yang sama memakai lokasi yang sama. Tes Rust memakai basis data sementara terpisah. Tutup Mas Rudex sebelum membuat salinan manual. Jangan masukkan berkas basis data atau informasi pribadi ke Git.

## Alur penyimpanan

1. [App.svelte](../src/App.svelte) menangani formulir dan menampilkan hasil.
2. [Fungsi pemanggil](../src/lib/api/semesters.ts) mengirimkan data ke [perintah Tauri](../src-tauri/src/lib.rs).
3. Rust memeriksa aturan di [academics.rs](../src-tauri/src/academics.rs).
4. [db.rs](../src-tauri/src/db.rs) menjalankan migrasi dan transaksi SQLite. Jika penulisan gagal, tampilan tetap mempertahankan isian.

Semester pertama otomatis aktif. Semester tambahan disimpan sebagai rencana sampai dipilih. Gunakan Wi-Fi atau file JSON untuk memindahkan data.

## Bantuan

- **Pengingat tidak muncul?** Coba [uji notifikasi](#notifikasi-saat-aplikasi-ditutup) lalu periksa izin sistem.
- **File cadangan meminta kata sandi?** Gunakan kata sandi saat mengekspor file. Kata sandi kunci aplikasi bisa berbeda. [Lihat langkah pemulihan](#cadangan-dan-pindah-laptop).
- **Data di laptop dan HP berbeda?** Ekspor keduanya sebelum memilih [perangkat sumber](#sinkronisasi-lokal-lewat-wi-fi). Sinkronisasi mengganti data di perangkat tujuan.
- **Masih bermasalah?** [Laporkan bug](https://github.com/zenivish/mas-rudex/issues/new/choose) memakai data simulasi. Untuk celah keamanan, gunakan [laporan privat](../.github/SECURITY.md).

[Kembali ke awal](#panduan-mas-rudex) · [Cara mencopot aplikasi](../PRIVACY.md#unduhan-instalasi-dan-pencopotan)

# Panduan Mas Rudex

Mas Rudex v1.4.1 untuk Windows x64 dan Android menyimpan data kuliah di perangkatmu tanpa akun. Catat tugas walau baru tahu judulnya. Setelah membuat semester, kamu bisa mengatur kelas dan tenggat sesuai zona waktu kampus.

[Unduh rilis v1.4.1 untuk Android atau Windows](https://github.com/zenivish/mas-rudex/releases/tag/v1.4.1) · [Hasil uji v1.4.1](uji-v141.md) · [Belajar Rust lewat sinkronisasi](belajar-rust-v012.md)

**Sebelum memperbarui**, simpan salinan data dari versi lama lewat **Data → Ekspor JSON** jika tersedia. v0.13 menambahkan tabel kegiatan kalender. Aplikasi bisa membuka cadangan lama. Gunakan versi yang sama di kedua perangkat saat memindahkan data kalender.

## Atur dasbor dan ukuran teks

Di **Hari ini**, tekan ikon pengaturan di samping judul. Pilih bagian yang ingin ditampilkan, atur urutannya, lalu tekan **Simpan**. Untuk mengubah ukuran teks, buka **Pengaturan → Tema** dan tekan **A−** atau **A+**. Ukuran berubah langsung dari 90% sampai 125% dan tersimpan di perangkat itu.

## Sinkronisasi lokal lewat Wi-Fi

Mas Rudex bisa menyalin data dari laptop ke HP atau sebaliknya tanpa akun dan tanpa server internet. Pilih **satu sumber** setiap kali menyinkronkan. Kalau dua perangkat sama-sama diubah, ekspor keduanya lebih dulu. Data tidak digabung otomatis.

1. Hubungkan kedua perangkat ke Wi-Fi pribadi yang sama. Buka **Pengaturan → Data dan cadangan → Sinkronisasi Wi-Fi** di Windows dan **Menu → Data dan cadangan → Sinkronisasi Wi-Fi** di HP.
2. Pilih **Kirim** pada perangkat dengan data terbaru dan **Terima** pada perangkat tujuan. Laptop selalu menampilkan QR, termasuk saat menerima dari HP.
3. Pilih alamat IPv4 Wi-Fi laptop, lalu buat QR. Pindai lewat aplikasi di HP dalam dua menit. Jika kamera tidak tersedia, pilih **Lihat kode untuk disalin** di laptop dan **Masukkan kode manual** di HP. Jaga kerahasiaan QR dan kodenya. Pindai hanya dari perangkat sendiri.
4. Periksa alamat di HP. Tekan **Kirim salinan** atau **Terima salinan**. Biarkan aplikasi terbuka sampai selesai.
5. Di penerima, periksa ringkasan lalu pilih **Ganti data dan pulihkan**. Tombol ini mengganti **seluruh data akademik**. Batal mempertahankan data lama. Untuk mengembalikan keadaan sebelumnya, buka **Data dan cadangan → Sebelum pemulihan terakhir**.

Salinan maksimal 32 MiB dan mencakup seluruh semester, kontak dosen, kelas, tugas, pengingat, riwayat belajar per tugas, laporan dan template. Profil AI, kunci, tema dan chat agen umum tetap di perangkat asal. Aplikasi membuka koneksi sementara hanya saat diminta. Jika gagal, periksa izin jaringan, alamat laptop dan apakah Wi-Fi mengizinkan komunikasi antarperangkat. Jangan buka port router ke internet.

**Android.** Gunakan APK rilis dari repositori ini. Izin kamera dipakai untuk membaca QR. Profil AI Android berada di memori selama proses aplikasi berjalan. Setelah proses berhenti, sambungkan lagi bila perlu. Model lokal di 127.0.0.1 harus berjalan di HP itu sendiri. Lihat [izin pengingat](#notifikasi-saat-aplikasi-ditutup). Gunakan pemilih file Android saat mengekspor laporan dan cadangan.

[Catatan build Android dan pengujian](uji-v012.md)

## Agen akademik

Pilih **Agen AI** di navigasi samping atau bawah. Percakapan memakai satu halaman penuh. Tekan Enter untuk mengirim dan Shift + Enter untuk baris baru di laptop. Tiga saran tugas teratas dihitung di perangkat. Untuk bertanya tentang jadwal, meminta rencana belajar atau mengusulkan perubahan, hubungkan penyedia AI pilihanmu.

1. Tulis pertanyaan, misalnya “Besok aku kuliah di mana?” atau “Jadwalkan ulang tenggat laporan linked list ke Jumat pukul 18.00”.
2. Buka **Data yang dikirim**. Agen memilih konteks sesuai pertanyaan. Periksa pratinjau, lalu matikan tugas atau jadwal bila perlu. Untuk mencari tugas berdasarkan pengajar, centang **Nama dosen**. Agen tidak menyertakan kontak, isi laporan atau riwayat asisten dalam ringkasan.
3. Periksa tujuan, lalu klik **Kirim ke agen**. Secara bawaan, setiap pertanyaan berdiri sendiri. Aktifkan **Tanya jawab terakhir** untuk menyertakan pertanyaan sebelumnya dan maksimal 1.500 karakter jawabannya. Halaman menampilkan hingga 40 giliran percakapan selama sesi. **Percakapan baru** mengosongkannya. Periksa kembali jawaban AI, terutama tanggal dan jam.
4. Agen bisa mengusulkan tugas, tenggat, semester, mata kuliah, dosen, ruang, pertemuan atau kegiatan kalender. Untuk memindahkan kelas, sebutkan tanggal asal dan apakah perubahan berlaku sekali atau untuk seluruh seri. Periksa cakupan sebelum menyetujui. Mengganti nama ruang atau dosen memengaruhi semua semester yang memakainya.

![Percakapan di laptop dengan penyedia simulasi](chat-v012.png)

[Tampilan layar sempit](hp-v012.png)

## Estimasi dan Smart Priority

Isi **Estimasi total (menit)** saat membuat atau mengedit tugas. Untuk tugas 120 menit dengan tiga langkah yang sama beratnya, satu centang menyisakan 80 menit. Tanpa langkah, estimasi tetap utuh. Kolom ini boleh dikosongkan.

Aktifkan **Smart Priority** di tab Aktif halaman Tugas. Rust mendahulukan tugas terlambat, lalu menghitung waktu menuju tenggat dikurangi waktu kuliah dan sisa pekerjaan. Prioritas tinggi menaikkan urutan. [Lihat cara hitung dan batasnya](belajar-rust-v011.md). Fitur ini bekerja tanpa koneksi AI.

![Perkiraan sisa waktu dan urutan tugas](smart-v011.png)

## Menghapus mata kuliah atau semester

Buka **Mata kuliah** atau **Semester**, pilih **Hapus** di baris yang sesuai, lalu periksa dampaknya. Pertemuan yang sudah dibatalkan ikut terhapus. Data dosen dan ruangan tetap tersedia. Gunakan **Arsipkan** jika kamu ingin mempertahankan riwayat semester.

- Secara bawaan tugas berubah menjadi draf tanpa kelas, tenggat atau status pengumpulan. Checklist, estimasi, riwayat asisten dan laporan tetap tersimpan.
- Jika centang simpan draf dilepas, seluruh tugas dalam pilihan beserta isinya ikut dihapus. Menghapus semester aktif tidak otomatis mengaktifkan semester lain.
- Sebelum menghapus, aplikasi menyimpan satu cadangan JSON lokal. Penghapusan dibatalkan jika pembuatan cadangan gagal, termasuk jika melebihi batas 32 MiB. Untuk memulihkan **seluruh data** ke kondisi sebelum penghapusan terakhir, buka **Data dan cadangan → Buka salinan penghapusan**. Ekspor dahulu bila ingin menyimpan perubahan yang lebih baru.

![Pratinjau penghapusan](hapus-v011.png)

![Agenda dengan jadwal, ruang kelas dan tenggat](agenda-v010.png)

## Agenda harian dan navigasi

- Pilih tanggal di baris mingguan atau gunakan tombol panah untuk melihat jadwal dan tenggat pada hari itu. Klik **Hari ini** untuk kembali.
- Tekan **Ctrl + K** untuk membuka menu atau mencari tugas lewat judul dan nama mata kuliah. Gunakan ↑ dan ↓, lalu Enter.
- Di **Tugas**, pilih judul untuk melihat ketentuan, mencentang langkah, membuka laporan atau menanyakan materi ke asisten. Ikon pensil membuka formulir lengkap.
- Gunakan tombol panah ganda untuk meringkas navigasi. Pada [layar sempit](seluler-v010.png), buka **Menu** di bawah atau tekan **+** untuk memilih pencatatan manual atau dengan AI. Versi ini berjalan di Windows x64.

![Daftar dan detail tugas dengan navigasi ringkas](tugas-v010.png)

## Menulis laporan

Di **Tugas**, buka tugas atau draf yang sudah tersimpan, lalu pilih **Buka laporan**. Setiap tugas memiliki satu laporan lokal. Kamu bisa menulis dan mengekspor tanpa profil AI.

![Ruang laporan untuk praktikum linked list](laporan-v09.png)

1. Mulai dari halaman A4 atau pilih **Pilih DOCX atau PDF**. Coba [template praktikum](template-v09.docx). Nama file dan salinan DOCX disimpan bersama isian. Mengganti template mengganti isi editor. Simpan atau ekspor salinan lama terlebih dahulu.
2. Pilih bagian dengan daftar atau tombol panah. Pada template bertanda, isi `{{judul}}`, `{{Nama}}`, `{{NIM}}` dan `{{isi}}`. Satu isian bisa dipakai berulang dalam paragraf dan tabel. Huruf besar dan kecil dibedakan. Template tanpa penanda dapat disunting per paragraf teks. PDF hanya menyumbang teks. Untuk laporan A4, awali baris dengan `# ` agar menjadi subjudul tebal di Word.
3. **Bantuan AI** bersifat opsional. Blok satu kalimat dan klik **Gunakan teks terpilih**, atau kerjakan bagian aktif. Klik **Susun draf** atau **Perbaiki teks**. Periksa instruksi, konteks dan tujuan pengiriman. Hanya **Minta usulan** yang mengirim permintaan penulisan. Sunting jawaban, pilih **Terapkan** atau **Abaikan**, dan periksa sendiri setiap klaim. Gunakan **Urungkan usulan** segera setelah menerapkan jika perlu.
4. **Baca** menampilkan isian untuk ditinjau. Pilih **Simpan laporan** sebelum menutup editor. **Ekspor DOCX** menyimpan perubahan dan membuat file baru di Unduhan. Buka di Word untuk memeriksa tata letak akhir. Menghapus laporan tidak menghapus tugas. Menghapus tugas juga menghapus laporan.

Gunakan DOCX tepercaya maksimal 4 MiB. Header, footer dan elemen di luar isi utama tidak menyediakan isian. Komentar dan metadata template dapat tetap ada di hasil ekspor. Periksa sebelum membagikan file. [Catatan pengujian](uji-v09.md) memuat batas format dan informasi privasi.

## Belajar dari tugasmu

Buka **Tugas**, pilih tugas atau draf yang sudah disimpan, lalu klik **Asisten belajar**. Jika belum ada profil, pilih **Atur AI**, uji model, lalu buka kembali asisten.

![Asisten belajar untuk praktikum linked list](asisten-v08.png)

1. Tulis pertanyaan atau pilih **Pahami tugas**, **Kerangka laporan**, **Jelaskan materi**, atau **Buat checklist**. Kamu bisa mengganti pertanyaan sebelum mengirim.
2. Jika dosen memberi template, pilih **Template PDF / DOCX**. Aplikasi membaca teks di laptop. Periksa isi yang akan dikirim dan sisakan bagian yang relevan. Untuk dokumen pindai, tempel teksnya sendiri.
3. Tekan **Kirim**. Asisten memakai judul, mata kuliah dan ketentuan yang tampil di konteks. Template hanya ikut sekali. Aktifkan **Sertakan tanya jawab terakhir** untuk pertanyaan lanjutan. Jawaban bisa keliru, jadi cocokkan dengan materi dosen.
4. Untuk checklist, sunting usulan satu langkah per baris. Klik **Tambahkan ke checklist**, **Kembali**, lalu **Simpan tugas** atau **Simpan draf**. Langkah yang sama dilewati.

Riwayat tersimpan per tugas di SQLite dan ikut dalam cadangan. **Hapus riwayat** hanya menghapus percakapan tugas tersebut dari database aktif. Menghapus tugas juga menghapus riwayatnya. Salinan terdahulu dan data yang telah diterima penyedia tetap terpisah.

## Impor jadwal dan kalender

Buka **Agen AI → Impor jadwal atau kalender**. Pintasan **Dibantu AI** dan **Impor kalender** membuka pemeriksaan yang sama. Kamu bisa memulainya sebelum punya semester atau profil AI.

Pilih PDF jadwal. Untuk tabel aSc yang dikenali, Mas Rudex mencocokkan jam, ruang dan nama dosen di perangkat. Kalau ada banyak kelas, cari kelasmu. Di pratinjau, klik **Tambahkan PDF jadwal atau kalender**, pilih kalender dan semester, lalu cek tanggal kuliah, UTS, UAS dan libur. Windows bisa membaca hasil pindai dengan OCR bawaan. Jika format belum terbaca, isi tanggal dan kegiatan sendiri atau gunakan model yang mendukung gambar. Periksa ulang hasil OCR, terutama tanggal yang dihitung dari jumlah minggu.

Saat mengimpor revisi, cocokkan semester, nama mata kuliah dan kelas. Bandingkan jadwal lama lalu pilih pertemuan yang ingin direvisi. Kamu juga bisa memakai **Koreksi lewat chat** untuk meminta perubahan pada satu baris draf. Tombol ini mengirim pesan, semester, nama mata kuliah, hari, jam dan ruang draf ke model pilihanmu.

Untuk file lain, ikuti langkah berikut. Coba jadwal contoh dalam bentuk [PDF](contoh-v07.pdf) atau [teks](contoh-v07.txt) atau tempel pesan dosen. Gunakan **Catat tugas** untuk tetap mengetik manual.

![Contoh PDF jadwal sebelum dianalisis](sumber-v07.png)

1. Pilih satu PDF, PNG, JPG, WebP, TXT, CSV atau TSV. Jika kolom tabel PDF bercampur, gunakan **Baca sebagai gambar** dengan model yang mendukung gambar. Sesuaikan tanggal acuan dengan tanggal pesan dosen untuk kata seperti “besok”.
2. Periksa tujuan pengiriman dan sumber, lalu klik **Analisis dengan AI**. Bandingkan hasilnya dengan **Lihat sumber**. Periksa nama mata kuliah, kelas, dosen, ruangan, waktu kuliah, pengulangan, tugas, ketentuan dan tenggat. AI bisa melewatkan baris atau menggabungkan dua kelas. Tambahkan atau hapus bagian sesuai kebutuhan.
3. Pilih semester aktif, perbarui tanggalnya secara eksplisit, atau buat semester baru. Jika hanya tahu durasinya, isi tanggal mulai dan gunakan tombol hitung akhir. Untuk semester 16 minggu mulai 1 Maret 2027, tanggal akhirnya 20 Juni. Jadwal mingguan baru melewati tanggal bertanda libur. UTS dan UAS tetap menampilkan jadwal reguler. Menambahkan atau menghapus kegiatan tidak mengubah pertemuan yang sudah tersimpan.
4. Klik **Simpan catatan**. Mas Rudex memeriksa bentrok dan melewati tugas atau jadwal yang sama. Jika ada kesalahan, perbaiki di pratinjau. Semester baru menjadi rencana jika sudah ada semester aktif. Untuk tugas tanpa mata kuliah, kosongkan tenggat agar bisa disimpan sebagai draf.

Ukuran maksimal setiap file 12 MiB. Pencarian lokal memeriksa hingga 200 halaman PDF. Untuk PDF lebih dari 30 halaman, pilih satu halaman sebelum analisis. Satu permintaan ekstraksi ke AI memuat maksimal empat gambar dan 16.000 karakter teks.

## Menghubungkan AI

Profil AI awal kosong. Kamu bisa mencatat secara manual tanpa penyedia. Jika ingin memakai AI, hubungkan satu profil di perangkat.

![Contoh deteksi dua layanan lokal](lokal-v012.png)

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

## Mulai mengatur kuliah

Di **Hari ini**, ikuti [panduan awal](panduan-v05.png) untuk membuat semester, menambahkan mata kuliah, dan menjadwalkan pertemuan. Pilih **Lewati** kalau ingin langsung mencatat tugas. Panduan bisa dibuka lagi selama pengaturan belum lengkap. Kalau kamu sudah punya file dari laptop lain, pilih **Punya cadangan?** lalu **Impor JSON**.

| Pintasan | Fungsi |
| --- | --- |
| Ctrl + N | Buka formulir tugas baru |
| Ctrl + K | Cari tugas dan menu. |
| Ctrl + Shift + D | Buka menu Data |
| Esc | Tutup dialog atau batalkan tindakan |

Pintasan berlaku di jendela Mas Rudex. Tutup dialog yang terbuka sebelum memakai pintasan lain.

## Cadangan dan pindah laptop

Buka **Pengaturan → Data dan cadangan** atau gunakan Ctrl + Shift + D. Mas Rudex menyalin semua semester, termasuk arsip, mata kuliah, dosen, ruangan, jadwal, kegiatan kalender, tugas beserta checklist, pengingat, riwayat asisten, serta laporan dan template DOCX yang disimpan. Tema tersimpan di perangkat masing-masing.

- **Cadangkan** menyimpan satu salinan manual di perangkat ini. **Perbarui** mengganti salinan manual setelah konfirmasi. Untuk memakainya, pilih **Pulihkan**.
- **Ekspor JSON** menghasilkan file baru di folder Unduhan. Simpan salinan di tempat pribadi di luar laptop. File berisi teks tanpa enkripsi, termasuk kontak dosen, isi catatan, pertanyaan dan jawaban asisten.
- **Impor JSON** membaca file Mas Rudex dengan format `mas-rudex/3`, `mas-rudex/2` atau `mas-rudex/1` hingga 32 MiB. Pilih file, periksa waktu pembuatan, semester aktif dan jumlah data, lalu pilih **Batal** atau **Ganti data dan pulihkan**. Untuk pemindahan, pindahkan file ekspor secara manual ke laptop tujuan.

**Pemulihan mengganti seluruh data kuliah di perangkat tujuan.** Perubahan dari dua perangkat tidak digabung. Sebelum menyelesaikan pemulihan, aplikasi menyimpan salinan otomatis dari data lama. Jika salah pilih file, segera buka **Data → Sebelum pemulihan terakhir → Buka salinan**. Salinan otomatis diganti pada pemulihan berikutnya. Jika punya data penting di kedua laptop, ekspor dari keduanya dahulu.

![Pratinjau pemulihan dengan data contoh](pemulihan-v05.png)

**Belum memiliki menu ekspor?** Tutup aplikasi dan salin `%LOCALAPPDATA%\id.masrudex.desktop\mas-rudex.sqlite3` ke folder cadangan sebelum menjalankan v1.4.1, termasuk lewat mode pengembangan. Aplikasi akan memperbarui struktur data. Versi lama mungkin tidak bisa membukanya lagi.

## Agenda harian

- **Hari ini** menampilkan kelas yang sedang berlangsung, kelas berikutnya, tugas terlambat, tenggat terdekat, serta draf. Tiap bagian tugas menampilkan hingga lima judul. Buka **Semua tugas** untuk sisanya.
- **Kalender** menandai tanggal yang memuat kelas, ujian, atau tenggat. Pilih tanggal untuk melihat isinya. Klik judul tugas untuk melihat detail.
- Di **Semester**, pilih **Arsipkan** untuk melihat jumlah tugas yang belum dikumpulkan sebelum mengonfirmasi. Agenda dan pengingat semester itu berhenti. Pilih **Aktifkan kembali** untuk melihat datanya lagi. Semester yang sebelumnya aktif berubah menjadi rencana.
- Klik ikon lonceng untuk mengatur semua pengingat. Bawaannya 15 menit sebelum kelas serta 1.440 dan 60 menit sebelum tenggat. Hilangkan centang untuk mematikan salah satu. Angka 0 berarti tepat saat kelas dimulai atau tugas jatuh tempo.

## Notifikasi saat aplikasi ditutup

Mulai **v1.5.0**, jadwal diserahkan ke sistem operasi. Buka **ikon lonceng → Uji notifikasi**. Setelah menyimpan tugas atau kelas, periksa jumlah waktu pengingat yang terjadwal. Beberapa pengingat pada menit yang sama bisa muncul sebagai satu notifikasi. Mengubah tenggat atau mengumpulkan tugas juga memperbarui jadwal.

- **Windows** — gunakan versi terpasang dengan pintasan menu Mulai. Izinkan notifikasi Mas Rudex di pengaturan Windows. Mas Rudex mendaftarkan hingga 4.096 waktu terdekat. Jika jumlahnya lebih banyak, buka aplikasi lagi untuk mengisi sisa jadwal.
- **Android** — ketuk **Uji notifikasi** dan izinkan notifikasi. Jika tersedia, buka **Izin alarm** untuk mengizinkan alarm tepat waktu. Tanpa izin itu, Android bisa menunda pengingat. Mas Rudex hanya mendaftarkan alarm terdekat. Saat alarm berbunyi, perangkat menjadwalkan yang berikutnya. Setelah ponsel dimulai ulang, buka kunci layar supaya jadwal bisa dipulihkan.
- **Batas sistem** — menutup aplikasi secara normal tetap membiarkan jadwal aktif. Setelah memilih **Paksa berhenti** di Android atau mencabut izin alarm, buka kembali Mas Rudex dan periksa izin. Mode Jangan Ganggu, penghemat baterai, perangkat mati atau laptop tertidur dapat menunda atau menyembunyikan notifikasi.

Judul tugas, kelas atau ruangan bisa terlihat pada notifikasi sistem. Sesuaikan pratinjau layar kunci jika perlu. Ringkasan di **Hari ini** menghitung waktu pengingat saat aplikasi tidak aktif, termasuk yang mungkin sudah ditampilkan sistem. Di v1.4.1, pengingat masih memerlukan aplikasi terbuka atau diminimalkan.

## Dari draf sampai terkumpul

1. Pilih **Catat tugas**, tulis judul, lalu tekan **Simpan draf**. Draf tanpa mata kuliah tetap terlihat ketika kamu berganti semester.
2. Buat semester dan mata kuliah. Buka draf, klik ikon pensil, pilih kelas dan isi tenggat kalau jamnya sudah pasti. Kalau dosen baru memberi tanggal, catat tanggal itu di **Ketentuan** dulu.
3. Tambah langkah di **Checklist**. Untuk tugas kelompok, buka **Prioritas, jenis, tautan dan catatan**. Tekan **Simpan tugas**. Cari judul atau gunakan filter untuk menemukan tugas itu lagi.
4. Setelah mengirim file ke dosen, klik lingkaran di samping tugas untuk memindahkannya ke **Selesai**. Ini hanya mengubah catatan lokal. Klik lingkaran lagi di tab **Selesai** untuk mengembalikannya ke **Belum dimulai**. Checklist tetap tersimpan.
5. Halaman Tugas menampilkan tenggat terdekat lebih dulu. Label **Terlambat** hanya muncul pada tugas aktif yang melewati tenggat.

Di **Pengaturan → Tema**, pilih mode terang atau gelap, warna aksen dan apakah ilustrasi kampus ditampilkan. Perubahan tersimpan di penyimpanan lokal tampilan aplikasi. **Atur ulang** mengembalikan tema gelap hitam putih.

## Coba jadwal pertamamu

1. Simpan semester pertama dan pilih **Buka jadwal**. Kalau sudah ada semester aktif, pilih **Jadwal**.
2. Tambahkan dosen dan ruangan jika sudah diketahui. Keduanya bisa dipakai lintas semester. Buka **Mata kuliah** dan tambahkan kelas. Pengajar bisa dipilih lebih dari satu.
3. Buka **Jadwal** lalu pilih **Tambah pertemuan**. Isi tanggal pertama, pilih jam sesuai zona kampus, dan centang **Ulangi setiap minggu** bila perlu. Periksa jumlah pertemuan sebelum menyimpan. Maksimum 53 pertemuan per seri.
4. Pilih **Edit** untuk memindahkan satu pertemuan. **Batalkan** mempertahankan riwayat dan **Pulihkan** mengaktifkan kelas itu lagi. Jika waktu bertabrakan, periksa peringatannya sebelum memilih **Tetap simpan**.
5. Setelah jadwal tersimpan, rentang semester harus mencakup semua tanggal kelas, termasuk tanggal asal. Zona kampus terkunci agar jam kelas tetap konsisten.

## Belajar Rust

Mulai dengan [alur centang tugas](belajar-rust-v010.md) atau [cara kerja ruang laporan](belajar-rust-v09.md).

Coba [membaca jadwal dan menyimpan satu transaksi](belajar-rust-v07.md) atau pelajari [alur pengujian koneksi AI](belajar-rust-v06.md). Ikuti [alur impor dan pembatalan transaksi di Rust](belajar-rust-v05.md). Pelajari juga [cara Rust mengirim ringkasan dan membuka satu tugas](belajar-rust-v041.md). Pelajari [cara menghitung waktu pengingat dan menguji deadline tanpa menunggu](belajar-rust-v04.md).

Buka [alur satu tugas dari formulir ke Rust dan SQLite](belajar-rust-v03.md). Untuk mengulang dasar fungsi, coba [latihan membaca fungsi, menguji bentrok jadwal dan menelusuri satu klik Simpan](belajar-rust-v02.md).

Buka [academics.rs](../src-tauri/src/academics.rs). `SemesterInput` menampung empat isian dari formulir. `validate` meminjam data lewat `&self` sehingga nama, tanggal, dan zona waktu tetap bisa dipakai setelah diperiksa. Nilai `Ok(())` berarti pemeriksaan selesai, sedangkan `Err(...)` mengembalikan pesan yang dapat ditampilkan.

Coba baca [tes tanggal](../src-tauri/src/db/tests.rs) dan tebak kenapa 29 Februari 2027 ditolak. Untuk latihan, buat pengujian bahwa 29 Februari 2028 valid. Pilih tanggal mulai yang lebih awal. Jalankan tes tanpa menyentuh semester pribadi.

```powershell
npm.cmd run test:node
npm.cmd test
npm.cmd run build
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
```

## Di mana data disimpan?

Basis data Windows ada di `%LOCALAPPDATA%\id.masrudex.desktop\mas-rudex.sqlite3`. Folder yang sama menyimpan satu cadangan manual `cadangan.json` serta dua salinan otomatis `sebelum-pemulihan.json` dan `sebelum-penghapusan.json` setelah fitur tersebut digunakan. Versi pengembangan dan versi rilis dengan ID aplikasi yang sama memakai lokasi yang sama. Tes Rust memakai basis data sementara terpisah. Tutup Mas Rudex sebelum membuat salinan manual. Jangan masukkan berkas basis data atau informasi pribadi ke Git.

## Alur penyimpanan

1. [App.svelte](../src/App.svelte) menangani formulir dan menampilkan hasil.
2. [Fungsi pemanggil](../src/lib/api/semesters.ts) mengirimkan data ke [perintah Tauri](../src-tauri/src/lib.rs).
3. Rust memeriksa aturan di [academics.rs](../src-tauri/src/academics.rs).
4. [db.rs](../src-tauri/src/db.rs) menjalankan migrasi dan transaksi SQLite. Jika penulisan gagal, tampilan tetap mempertahankan isian.

Semester pertama otomatis aktif. Semester tambahan disimpan sebagai rencana sampai dipilih. Gunakan Wi-Fi atau file JSON untuk memindahkan data. [Spesifikasi MVP](mvp.md) menjelaskan rencana awal. Baca [hasil uji v0.13](uji-v013.md), [hasil uji v0.12](uji-v012.md), [hasil uji v0.11](uji-v011.md), [hasil uji v0.10](uji-v010.md), [hasil uji v0.9](uji-v09.md), [hasil uji v0.8](uji-v08.md), [hasil uji v0.7](uji-v07.md), [hasil uji v0.6](uji-v06.md), [hasil uji v0.5](uji-v05.md), [hasil uji v0.4.1](uji-v041.md) dan [catatan versi sebelumnya](uji-v04.md).

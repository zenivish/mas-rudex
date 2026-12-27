# Mas Rudex

Gunakan bahasa Indonesia santai dan ringkas. Baca PROJECT_STATUS.md lalu cek `git status -sb`. Mulai chat baru per versi besar. Jangan muat ulang seluruh riwayat.

## Kerja hemat token

- Terapkan Ponytail full untuk coding, UI UX Pro Max saat menyentuh antarmuka dan Humanizer untuk tulisan. Baca petunjuk relevan sekali per sesi.
- Pecah perubahan menjadi tahap kecil dengan hasil yang bisa diuji. Utamakan kode dan dependensi yang sudah ada.
- Cari simbol dengan `rg -n` lalu baca blok yang relevan. Gunakan peta kode jika perlu menelusuri beberapa fungsi. Baca sumber untuk memastikan hasil. Hindari membaca ulang file yang tidak berubah.
- Batasi keluaran alat sekitar 300 token per panggilan secara default. Perluas bila diagnosis atau keselamatan memerlukannya. Simpan log panjang di work/, laporkan ringkasan dan kesalahan. Tunggu proses selesai dengan jeda panjang. Hindari polling berulang.
- Uji area yang berubah dahulu. Saat rilis jalankan pemeriksaan lengkap yang relevan. Gunakan screenshot untuk perubahan visual penting dan pemeriksaan otomatis untuk lebar lain. Jangan kurangi pengujian keamanan atau integritas data.
- Gunakan data simulasi. Jangan pasang aplikasi atau mengubah data pribadi tanpa izin. Jangan kirim kunci, log, indeks, atau data kuliah ke Git.
- Perbarui hanya bagian dokumentasi yang berubah. Rangkum Rust dan alur kode di akhir. Jika diminta menerbitkan, lakukan satu publikasi per versi setelah verifikasi. Pisahkan build percobaan dari rilis.

## Peta kode lokal

- Mulai dari `node scripts/map.cjs --flow agenda_data academic_data` untuk menelusuri perintah Tauri dari Svelte atau TypeScript ke Rust. Hanya nama literal di `invoke` yang terbaca. Pastikan panggilan dinamis dan SQL dengan `rg`.
- Untuk lokasi saja gunakan `node scripts/map.cjs --loc semesterInfo detect_local`. Jalur UI relatif ke `src`, Rust ke `src-tauri/src`. Jika nama ganda, ulangi pakai ID seperti `ui:agenda_load` atau `ai_run`.
- Tanpa opsi tampil maksimal tiga pemanggil (←) dan tiga fungsi yang dipanggil (→). Pilih `--in` atau `--out` untuk satu arah, `--all` jika perlu sisanya. Tanda `?` berarti dugaan atau lokasi belum ditemukan.
- `node scripts/map.cjs --update` hanya membangun ulang indeks yang hilang atau terdeteksi usang. Simpan keduanya di perangkat. Tanpa CLI gunakan `rg`. Untuk menyiapkan ulang di Windows jalankan `python -m venv work/graphenv` lalu `work/graphenv/Scripts/python.exe -m pip install graphifyy==0.9.134`. Hindari pemasangan global, watcher dan analisis semantik cloud.

## Pengukuran

Di awal dan menjelang akhir setiap versi, jalankan `node scripts/tokens.cjs` dari Codex. Catat selisih uncached, cached dan output di PROJECT_STATUS.md beserta lingkup kerja. Hitung per chat, jangan kurangi angka antar-chat. Bila penghitung turun, berkas sesi berubah atau log tidak tersedia, tandai data tidak lengkap. Angka merupakan perkiraan aktivitas, bukan tagihan. Bandingkan pekerjaan setara untuk menilai target pengurangan 30–60% input baru.

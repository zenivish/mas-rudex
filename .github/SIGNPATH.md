# Rilis Windows lewat SignPath

[Code signing policy](../CODE_SIGNING.md) menetapkan siapa yang boleh menyetujui rilis. Jalankan [Windows release](workflows/windows-release.yml) di repo `zenivish/mas-rudex`. Mode manual hanya menguji build. Setelah SIGNPATH_ORGANIZATION_ID diatur di tingkat repo, mode tag menghasilkan draf GitHub Release setelah dua persetujuan. Keduanya memakai runner GitHub.

## Sebelum mengajukan

1. Periksa [syarat Foundation](https://signpath.org/terms). Pastikan lisensi proyek dan komponen yang dikemas memenuhi syarat, kepemilikan repo jelas, peran pengelola benar dan semua anggota tim memakai MFA di GitHub. Aktifkan MFA di SignPath saat akun tersedia.
2. Pastikan README, [privasi](../PRIVACY.md), kebijakan penandatanganan, petunjuk pencopotan dan workflow bisa dibaca tanpa login. Tautkan kedua kebijakan dari halaman unduhan dan catatan rilis. Tandai installer lama yang belum ditandatangani.
3. Di **Actions → Windows release → Run workflow**, pilih `main`. Periksa hasil build, tes dan pengemasan percobaan. Simpan URL run untuk [formulir](https://signpath.org/apply). Sertakan bukti penggunaan dan riwayat rilis yang dapat diperiksa publik.

## Konfigurasi setelah diterima

- Ikuti [integrasi GitHub resmi](https://docs.signpath.io/trusted-build-systems/github). Hubungkan GitHub.com sebagai Trusted Build System dan batasi ke repo serta workflow di atas. Jika perlu memasang aplikasi GitHub SignPath, beri akses hanya ke repo ini. Wajibkan runner yang dikelola GitHub dan persetujuan manusia untuk **setiap** permintaan rilis. Pisahkan akun approver dari token yang hanya memiliki izin submitter.
- Di proyek SignPath, buat atau minta dua Artifact Configuration. Gunakan slug `windows-binaries` untuk [aplikasi dan uninstaller](windows-binaries.xml), lalu `windows-setup` untuk [installer](windows-setup.xml). Salin isi masing-masing XML. Keduanya menerima ZIP GitHub Actions dan mewajibkan parameter `version` tanpa awalan `v`. Periksa [contoh pembatasan metadata](https://docs.signpath.io/artifact-configuration/examples) bila konfigurasi berubah.
- Lindungi `main` dan tag `v*` dengan ruleset GitHub. Batasi pembuatan tag ke pengelola rilis, cegah pemindahan atau penghapusan tag, dan tinjau perubahan workflow, skrip build, dependensi serta kedua lockfile. Batasi environment `windows-signing` ke **tag** `v*`. Jangan beri akses rahasia ke `windows-preview`.

Simpan SIGNPATH_ORGANIZATION_ID di **Settings → Secrets and variables → Actions → Variables** pada tingkat repo setelah konfigurasi siap. Workflow memeriksanya sebelum membuka environment. Isi nilai lain di **Settings → Environments → windows-signing**. Jangan simpan nilai token di repo atau log.

| Jenis | Nama | Nilai |
| --- | --- | --- |
| Secret | `SIGNPATH_API_TOKEN` | Token khusus submitter untuk kebijakan rilis ini |
| Variable | `SIGNPATH_ORGANIZATION_ID` | ID organisasi SignPath |
| Variable | `SIGNPATH_PROJECT_SLUG` | Slug proyek yang disetujui |
| Variable | `SIGNPATH_SIGNING_POLICY_SLUG` | Slug kebijakan produksi dengan persetujuan manual |

## Uji lokal tanpa sertifikat

Gunakan PowerShell 7 dari root repo di Windows x64 setelah `npm.cmd ci`. Skrip memakai NSIS 3.13 yang disediakan Tauri. Bila versi Tauri berubah, periksa kembali jalur kompiler dan template yang dihasilkan.

```powershell
$env:CARGO_TARGET_DIR = Join-Path $PWD 'src-tauri\target'
npm.cmd run tauri -- build --ci --bundles nsis --no-sign -- --locked
if ($LASTEXITCODE) { throw 'Build gagal' }
./scripts/test-uninstall.ps1
./scripts/signpath.ps1 Prepare
./scripts/signpath.ps1 Preview
```

Hasil di `src-tauri/target/release/signpath/preview` tidak bertanda tangan. Jangan unggah sebagai rilis. Tahap `Prepare` mengambil uninstaller yang dibuat NSIS. `Preview` menguji pengemasan ulang dengan input tanpa tanda tangan. Hanya tahap `Pack` yang menerima aplikasi dan uninstaller bertanda tangan. Tahap `Verify` memeriksa installer akhir sebelum membuat berkas SHA-256.

## Rilis baru

1. Setelah konfigurasi siap, samakan versi stabil di `package.json`, `package-lock.json`, `src-tauri/tauri.conf.json`, `src-tauri/Cargo.toml` dan `src-tauri/Cargo.lock`. Tinjau perubahan sejak rilis sebelumnya. Pastikan CI lulus di `main`. Perbarui status program di README dan kebijakan saat persetujuan benar-benar diterima.
2. Dorong satu tag baru `vX.Y.Z` pada commit yang sudah ditinjau di `main`. Jangan gunakan ulang tag lama. Run manual pada tag pun tetap hanya simulasi.
3. Cocokkan repo, workflow, commit, versi, hasil tes dan kedua nama EXE sebelum menyetujui permintaan pertama. Periksa run yang sama dan nama installer sebelum menyetujui permintaan kedua. Waktu tunggu masing-masing 45 menit. Tolak jika ada perbedaan. Jika gagal, periksa log dan permintaan lama sebelum mengulang run. Jangan mengganti paket dengan hasil lokal.
4. Periksa draf dan SHA-256. Ikuti [uji pemasangan dan pencopotan](CONTRIBUTING.md#rilis-windows) dengan data simulasi, termasuk tanda tangan aplikasi dan uninstaller setelah dipasang. Pastikan catatan rilis memuat fungsi aplikasi, tautan **Code signing policy**, kebijakan privasi dan atribusi SignPath. Terbitkan hanya setelah pemeriksaan selesai. Perbarui tautan unduhan dan hasil uji di README.

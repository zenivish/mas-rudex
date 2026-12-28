# Code signing policy

Mas Rudex menyiapkan pengajuan ke SignPath Foundation. Installer Windows v1.6.0 belum ditandatangani. Kebijakan ini berlaku untuk rilis Windows x64 yang catatan rilisnya menyebut SignPath. APK Android memakai kunci terpisah.

Atribusi untuk rilis yang disetujui dan ditandatangani melalui program ini berlaku sebagai berikut.

Free code signing provided by [SignPath.io](https://about.signpath.io/), certificate by [SignPath Foundation](https://signpath.org/).

## Siapa yang bertanggung jawab?

| Peran | Anggota | Tanggung jawab |
| --- | --- | --- |
| Author / committer | [@zenivish](https://github.com/zenivish) | Memelihara kode, konfigurasi build dan tag rilis. |
| Reviewer | [@zenivish](https://github.com/zenivish) | Meninjau setiap kontribusi dari luar tim sebelum digabung, termasuk perubahan dependensi dan workflow. |
| Approver | [@zenivish](https://github.com/zenivish) | Memeriksa asal build dan menyetujui atau menolak setiap permintaan di SignPath secara manual. |

Anggota tim wajib memakai autentikasi multifaktor di GitHub dan SignPath. Token otomasi hanya boleh mengajukan permintaan. Jika tanggung jawab berubah, pengelola memperbarui daftar ini dan hak akses sebelum rilis berikutnya.

## Apa yang ditandatangani?

[Workflow Windows](.github/workflows/windows-release.yml) membangun kode dari tag stabil di riwayat `main` pada runner yang dikelola GitHub. Pengelola memeriksa commit, hasil uji dan versi sebelum memberi persetujuan. Permintaan pertama mencakup `mas-rudex.exe` dan `uninstall.exe`. Setelah memeriksa kedua tanda tangan, workflow memasukkannya ke installer NSIS dan meminta persetujuan kedua untuk `Mas-Rudex-<versi>-Setup.exe`.

Setiap berkas harus mencantumkan nama produk `Mas Rudex` dan versi yang sama. Kami tidak mengajukan program pihak lain, hasil build lokal atau unggahan pengguna untuk ditandatangani. Pengelola menguji paket sebelum menerbitkan draf di [GitHub Releases](https://github.com/zenivish/mas-rudex/releases).

## Cara memeriksa unduhan

Unduh installer dan berkas `.sha256` dari rilis yang sama. Buka **Properties → Digital Signatures** di Windows. Untuk rilis SignPath, periksa nama penerbit **SignPath Foundation**, status tanda tangan dan stempel waktu. Kamu juga bisa memakai PowerShell di folder unduhan.

```powershell
$file = Read-Host 'Nama file installer'
Get-AuthenticodeSignature -LiteralPath $file | Format-List Status, SignerCertificate, TimeStamperCertificate
Get-FileHash -LiteralPath $file -Algorithm SHA256
Get-Content -LiteralPath "$file.sha256"
```

Jika tanda tangan yang dijanjikan hilang, tidak valid atau hash berbeda, jangan jalankan berkas. [Laporkan secara privat](.github/SECURITY.md) dengan URL rilis dan hash. Pengelola akan menyelidiki laporan bersama SignPath Foundation. Dugaan penyalahgunaan sertifikat juga bisa dilaporkan ke [SignPath](mailto:support@signpath.io).

Baca [Kebijakan privasi](PRIVACY.md) untuk mengetahui kapan data keluar dari perangkat.

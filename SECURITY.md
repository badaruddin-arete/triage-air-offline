# Kebijakan Keamanan

## Versi yang didukung

| Versi | Dukungan perbaikan keamanan |
| --- | --- |
| 1.0.x | Ya |
| < 1.0 | Tidak |

## Sifat data

Repositori ini mencatat data korban bencana: kategori triase, status penanganan, kode wilayah, penanda kelompok rentan, serta nama dan catatan opsional. Data tersebut tergolong data kesehatan. Desain sengaja tidak menyimpan NIK atau nomor identitas kependudukan lain; korban diidentifikasi dengan nomor kartu triase.

## Model ancaman

| Ancaman | Dampak | Perlindungan pada v1.0 | Rencana |
| --- | --- | --- | --- |
| Perangkat posko atau ponsel relawan hilang | Berkas replika (`*.tao`) atau basis data IndexedDB dapat dibaca pihak lain | Belum ada enkripsi saat diam. Petugas perlu mengandalkan kunci layar dan enkripsi bawaan perangkat | Enkripsi berkas replika dan IndexedDB dengan kunci operasi di lapisan adapter |
| Kurir atau perangkat perantara tidak tepercaya | Isi paket dapat dibaca; paket dapat diubah atau dibuang | Setiap bundle membawa hash BLAKE3. Bundle yang hash-nya tidak cocok ditolak dan tidak digabung ke state. Hash hanya mendeteksi kerusakan, bukan pemalsuan, karena pihak yang mengubah isi dapat menghitung ulang hash | Enkripsi paket dan tanda tangan Ed25519 per perangkat di lapisan adapter |
| Replika yang mengirim data palsu | Kategori triase, status, atau stok yang salah tersebar ke replika lain | Penilaian triase serentak dipertahankan sebagai konflik yang terlihat, bukan ditimpa diam-diam. Status korban hanya dapat bergerak maju. Tidak ada autentikasi asal data | Tanda tangan per perangkat dan daftar perangkat yang diizinkan per operasi |
| Dua perangkat memakai nomor replika yang sama | Konvergensi tidak lagi terjamin karena titik sebab-akibat (dot) dapat bertabrakan | CLI meminta nomor replika eksplisit saat `init`; antarmuka web membangkitkan nomor acak 32-bit dengan `crypto.getRandomValues` | Pendaftaran nomor replika oleh koordinator operasi sebelum penerjunan |
| Paket atau ringkasan berukuran sangat besar atau rusak | Pemakaian memori berlebih saat dekode | Penerima menolak paket di atas 64 MiB dan ringkasan sinkron di atas 16 MiB sebelum diurai; CLI membaca berkas dengan batas yang sama sehingga berkas besar tidak dimuat penuh ke memori. Dekode CBOR menolak struktur yang tidak sesuai skema | Batas yang dapat diatur per operasi |
| Delta palsu atas nama replika penerima | Nomor urut log lokal bertabrakan dengan mutasi berikutnya sehingga replika menyimpang | Delta yang mengaku berasal dari nomor replika penerima tetapi tidak ada di log lokal ditolak dan dilaporkan sebagai bundle yang ditolak | Tercakup oleh tanda tangan per perangkat |
| Stempel waktu masa depan dari replika jahat | Register LWW (lokasi, catatan) dimenangkan oleh nilai palsu; jam hibrida penerima ikut melompat maju | Tidak ada pada v1.0. Pembatasan lompatan jam ditolak karena perangkat yang jamnya kembali ke awal setelah baterai habis akan kehilangan suntingan lokal tanpa peringatan | Tanda tangan per perangkat dan daftar perangkat yang diizinkan |
| Injeksi formula pada ekspor CSV | Sel yang diawali `=`, `+`, `-`, `@`, tab, atau carriage return dieksekusi sebagai formula saat dibuka di aplikasi lembar kerja | Sel tersebut diawali tanda kutip tunggal sebelum dikutip sesuai RFC 4180 | Tidak ada |
| Berkas replika rusak saat daya padam | State lokal hilang | Berkas ditulis ke berkas sementara, di-`fsync`, lalu diganti nama secara atomik | Tidak ada |

## Batasan Teknis v1.0 & Peta Jalan v1.1

Pada v1.0.0, payload belum dienkripsi dan antarmuka web belum memiliki Service Worker penuh. Keduanya keputusan lingkup rilis.

Integritas state pada v1.0 dijamin melalui metadata kausal CRDT: setiap delta membawa titik sebab-akibat (nomor replika dan nomor urut), sehingga delta ganda tidak diterapkan ulang dan replika yang menerima himpunan delta yang sama mencapai state yang sama. Hash BLAKE3 menambah deteksi kerusakan. Kedua mekanisme ini tidak membuktikan keaslian asal data: pihak yang memegang paket dapat mengubah isi, menghitung ulang hash, atau membuat delta atas nama replika lain.

Dijadwalkan untuk v1.1:

1. Tanda tangan Ed25519 per perangkat pada setiap delta dan daftar kunci perangkat yang diizinkan per operasi.
2. Enkripsi payload paket serta enkripsi saat diam untuk berkas replika dan IndexedDB.
3. Service Worker penuh untuk antarmuka web.
4. Pemadatan log delta.

## Pemeliharaan dependensi

Dependabot (`.github/dependabot.yml`) memeriksa dependensi Cargo, npm, dan GitHub Actions setiap pekan. Peringatan kerentanan dan pembaruan keamanan otomatis diaktifkan oleh pemilik repositori; langkahnya ada di [`docs/PANDUAN-UNGGAH.md`](docs/PANDUAN-UNGGAH.md).

## Di luar cakupan

Di luar cakupan: keamanan kanal transport (USB, LAN, radio), sistem operasi perangkat, dan integrasi dengan sistem pemerintah.

## Melaporkan celah keamanan

Mohon jangan membuka *issue* publik untuk celah keamanan. Laporkan secara privat melalui fitur **Security → Report a vulnerability** (GitHub Private Vulnerability Reporting) pada repositori ini. Sertakan:

1. Versi atau *commit* yang diuji.
2. Langkah reproduksi, termasuk berkas paket atau replika contoh bila ada. Gunakan data fiktif, jangan data korban sebenarnya.
3. Dampak yang diperkirakan.

Penyusun akan mengonfirmasi penerimaan laporan dan membahas jadwal perbaikan melalui kanal yang sama.

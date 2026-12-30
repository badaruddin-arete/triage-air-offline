# triage-air-offline

Cerita desainnya: [Arsitektur Tanpa Sinyal (MS-SI-001)](https://www.behance.net/gallery/260626511/Arsitektur-Tanpa-Sinyal-Apa-yang-Tetap-Bekerja) · [Makalah kerja](https://doi.org/10.5281/zenodo.25765418)

[![CI](https://github.com/badaruddin-arete/triage-air-offline/actions/workflows/ci.yml/badge.svg)](https://github.com/badaruddin-arete/triage-air-offline/actions/workflows/ci.yml)
[![Pages](https://github.com/badaruddin-arete/triage-air-offline/actions/workflows/pages.yml/badge.svg)](https://github.com/badaruddin-arete/triage-air-offline/actions/workflows/pages.yml)
[![codecov](https://codecov.io/gh/badaruddin-arete/triage-air-offline/graph/badge.svg)](https://codecov.io/gh/badaruddin-arete/triage-air-offline)
[![Lisensi kode: Apache-2.0](https://img.shields.io/badge/kode-Apache--2.0-blue.svg)](LICENSE)
[![Lisensi konten: CC BY 4.0](https://img.shields.io/badge/konten-CC%20BY%204.0-lightgrey.svg)](LICENSE-CONTENT)
[![MSRV 1.88](https://img.shields.io/badge/MSRV-1.88-orange.svg)](Cargo.toml)
[![Notion: pelacak riset](https://img.shields.io/badge/Notion-pelacak%20riset-000000?logo=notion&logoColor=white)](https://salt-pisces-192.notion.site/43795901f67181599887d190886a27c9)
[![DOI](https://zenodo.org/badge/DOI/10.5281/zenodo.25278115.svg)](https://doi.org/10.5281/zenodo.25278115)

Sinkronisasi triase korban dan logistik bencana berbasis CRDT untuk perangkat yang bekerja tanpa jaringan.

## Ringkasan

`triage-air-offline` adalah mesin pencatatan dan sinkronisasi untuk fase tanggap darurat bencana. Setiap perangkat (ponsel relawan, laptop posko, perangkat puskesmas) mencatat triase korban dan stok logistik secara lokal tanpa koneksi. Ketika dua perangkat bertemu atau ketika kurir membawa berkas paket, perangkat bertukar perubahan yang belum dimiliki pihak lain. Setelah menerima himpunan perubahan yang sama, seluruh perangkat mencapai keadaan yang sama tanpa server pusat.

> [!WARNING]
> **Peringatan penggunaan.** `triage-air-offline` adalah purwarupa riset dan edukasi, **bukan alat triase klinis maupun sistem tanggap darurat siap pakai**. Perangkat lunak ini belum divalidasi di lapangan dan belum ditinjau oleh tenaga kesehatan atau BPBD. Keputusan medis dan operasi tanggap darurat tetap mengikuti prosedur resmi dan penilaian petugas yang berwenang. Peringatan ini bukan syarat tambahan lisensi.

Komponen:

| Komponen | Isi |
| --- | --- |
| `crates/triage-core` | Domain dan CRDT murni (tanpa I/O, tanpa jam sistem, tanpa bilangan acak) |
| `crates/triage-wasm` | Jembatan WebAssembly untuk antarmuka peramban |
| `crates/triage-cli` | Program baris perintah `triage` untuk laptop posko |
| `web/` | Antarmuka peramban TypeScript (`tsc --strict`) dengan penyimpanan IndexedDB |
| `fixtures/` | Skenario uji fiktif berlatar Indonesia |

Status: versi 1.1.0, prototipe untuk evaluasi. Belum diuji dalam operasi tanggap darurat nyata.

Demo antarmuka web: <https://badaruddin-arete.github.io/triage-air-offline/>.

## Masalah

Pada fase awal tanggap darurat, pendataan korban dan logistik berjalan serentak di banyak titik, sementara jaringan seluler dan listrik sering terganggu. Pencatatan yang bertumpu pada formulir kertas, spreadsheet per posko, dan pesan grup obrolan menimbulkan tiga kegagalan berulang:

1. **Duplikasi dan kehilangan pembaruan.** Pembaruan status korban dapat tertimpa versi lama ketika spreadsheet digabung.
2. **Konflik penilaian triase yang tidak terlihat.** Bila dua petugas menilai korban yang sama dengan kategori berbeda, penggabungan berbasis "siapa terakhir menyimpan" menyembunyikan konflik yang secara klinis perlu ditinjau ulang.
3. **Tidak ada urutan prioritas pengiriman.** Saat kapasitas kanal sangat kecil, data korban kategori MERAH dikirim bersama data rutin tanpa urutan.

Repositori ini menjawab rumusan berikut: bagaimana merancang mesin sinkronisasi yang (a) tetap dapat menulis di setiap perangkat tanpa koneksi, (b) menjamin konvergensi tanpa koordinator pusat, (c) menampilkan konflik triase alih-alih menyelesaikannya diam-diam, dan (d) mengirim data sesuai urutan prioritas kemanusiaan melalui kanal store-carry-forward berkapasitas kecil.

## Landasan Ilmiah & Metodologi

### Literatur

Temuan di bawah diringkas dari abstrak makalah. Teks lengkap belum ditelaah.

| No. | Rujukan | Temuan konseptual | Pemakaian di repositori |
| --- | --- | --- | --- |
| L1 | Almeida (2024), *ACM Computing Surveys* 57(2). [doi:10.1145/3695249](https://doi.org/10.1145/3695249) | CRDT berbasis operasi dan berbasis state, termasuk varian delta-state; replika yang menerima pembaruan yang sama memiliki state ekuivalen meski urutan terima berbeda, termasuk saat partisi jaringan. | Pemilihan delta-state CRDT dan sifat join (komutatif, asosiatif, idempoten) yang diuji sebagai properti P1–P3. |
| L2 | Kleppmann & Beresford (2017), *IEEE TPDS* 28(10), 2733–2746. [doi:10.1109/TPDS.2017.2697382](https://doi.org/10.1109/TPDS.2017.2697382) | Struktur JSON bersarang dapat digabung tanpa kehilangan pembaruan serentak, dan penggabungan tidak bergantung pada jaminan urutan dari jaringan. | Bundle boleh tiba terlambat, ganda, atau tidak berurutan; penerapan paket bersifat idempoten. |
| L3 | Lieser, Alvarez, Gardner-Stephen, Hollick & Boehnstedt (2017), *2017 IEEE GHTC*, hlm. 1–9. [doi:10.1109/GHTC.2017.8239239](https://doi.org/10.1109/GHTC.2017.8239239) | Jaringan darurat pascabencana berbandwidth rendah sehingga pesan perlu diprioritaskan, dengan kebijakan prioritas yang dapat diubah sesuai situasi. | Kelas prioritas P0/P1/P2 dan `KebijakanPrioritas` yang dapat dikonfigurasi per operasi. |
| L4 | Rosas, Andrade & Hidalgo (2023), *Peer-to-Peer Networking and Applications* 16(1), 368–382. [doi:10.1007/s12083-022-01416-2](https://doi.org/10.1007/s12083-022-01416-2) | Buffer terbatas pada DTN membuat pesan terbuang; kontrol kongesti berbasis prioritas memperbaiki kinerja pesan prioritas tertinggi dengan konsekuensi pesan prioritas terendah lebih sering gagal. | Fungsi murni `evict`: buang bundle kedaluwarsa, lalu prioritas terendah, lalu yang tertua (properti P7). |
| L5 | Matracia, Saeed, Kishk & Alouini (2022), *IEEE Open Journal of the Communications Society* 3. [doi:10.1109/OJCOMS.2022.3192040](https://doi.org/10.1109/OJCOMS.2022.3192040) | Tinjauan teknologi komunikasi pascabencana: pemulihan infrastruktur darat, jaringan udara dan antariksa, serta lapisan jaringan termasuk DTN. | Penempatan repositori sebagai lapisan aplikasi yang netral terhadap transport. |

Celah yang diisi: L1 dan L2 membahas konvergensi data tanpa prioritas kemanusiaan, sedangkan L3 dan L4 membahas prioritas pesan tetapi memperlakukan pesan sebagai unit independen, bukan delta dari state yang harus konvergen. Repositori ini menggabungkan keduanya: delta CRDT yang dikemas sebagai bundle berprioritas.

### Standar triase START

Klasifikasi mengikuti START (*Simple Triage and Rapid Treatment*) sebagaimana dijelaskan Benson, Koenig & Schultz (1996), *Prehospital and Disaster Medicine* 11(2), 117–124, [doi:10.1017/S1049023X0004276X](https://doi.org/10.1017/S1049023X0004276X). Fungsi `klasifikasi_start` bersifat deterministik dengan empat kelas:

| Kode | Arti | Ketentuan pada `klasifikasi_start` |
| --- | --- | --- |
| `HIJAU` | Minor | Korban dapat berjalan |
| `HITAM` | Expectant/Deceased | Tidak bernapas, juga setelah jalan napas dibuka |
| `MERAH` | Immediate | Bernapas setelah jalan napas dibuka; atau laju napas lebih dari 30 per menit; atau nadi radial tidak teraba atau pengisian kapiler lebih dari 2 detik; atau tidak dapat mengikuti perintah sederhana |
| `KUNING` | Delayed | Tidak berjalan dan tidak memenuhi ketentuan MERAH atau HITAM |

Penilaian serentak yang berbeda disimpan dalam Multi-Value Register. Kategori sementara adalah kategori dengan prioritas penanganan tertinggi (urutan MERAH, KUNING, HIJAU, HITAM), dan korban ditandai untuk triase ulang sampai petugas mencatat penilaian baru.

### Landasan regulasi

Ruang lingkup data mengacu pada Undang-Undang Nomor 24 Tahun 2007 tentang Penanggulangan Bencana:

| Pasal | Pokok | Penerapan |
| --- | --- | --- |
| 48 | Penyelenggaraan tanggap darurat: pengkajian cepat, penentuan status darurat, penyelamatan dan evakuasi, pemenuhan kebutuhan dasar, pelindungan kelompok rentan, pemulihan prasarana vital | Huruf a, c, d, dan e menentukan data yang dicatat: triase, status evakuasi, stok logistik, penanda kelompok rentan |
| 49 | Pengkajian cepat atas cakupan lokasi, jumlah korban, kerusakan, gangguan layanan, dan sumber daya | `triage laporan`: jumlah korban per kategori, per status, per kode wilayah, serta defisit logistik |
| 50–51 | Kemudahan akses BNPB/BPBD dan penetapan status darurat | Konteks operasional; tidak diimplementasikan |
| 52 | Penyelamatan dan evakuasi melalui pencarian, pertolongan darurat, dan evakuasi korban | Status korban monoton: `DITEMUKAN` < `DIEVAKUASI` < `DIRAWAT` < `DIRUJUK` |
| 55 ayat (2) | Kelompok rentan: bayi, balita, dan anak-anak; ibu hamil atau menyusui; penyandang disabilitas; orang lanjut usia | Empat nilai penanda; korban berpenanda dinaikkan minimal ke prioritas P1 |

Repositori ini tidak memuat angka statistik bencana.

### Dokumentasi Riset & Catatan Desain

Matriks literatur, landasan regulasi, keputusan desain, rencana pengujian, dan hasil audit dicatat di halaman pelacak Notion: [triage-air-offline](https://salt-pisces-192.notion.site/43795901f67181599887d190886a27c9). Halaman itu menautkan kembali ke repositori ini.

## Arsitektur

```mermaid
flowchart TD
    subgraph CORE["Core Rust: triage-core, tanpa I/O"]
        direction LR
        DOMAIN["Domain korban<br/>dan algoritme START"]
        CRDT["CRDT: MV-Register, OR-Set,<br/>LWW-Register, Max-lattice, PN-Counter"]
        HLC["Hybrid Logical Clock"]
        SYNC["Log delta dan<br/>ringkasan sinkron"]
        BUNDLE["Bundle P0, P1, P2<br/>BLAKE3 dan CBOR"]
        DOMAIN --> CRDT
        HLC --> SYNC
        CRDT --> SYNC
        SYNC --> BUNDLE
    end

    subgraph JEMBATAN["WASM Bridge dan CLI: konversi tipe dan galat"]
        direction LR
        WASM["triage-wasm<br/>wasm-bindgen"]
        CLI["triage-cli<br/>clap, bantuan berbahasa Indonesia"]
    end

    subgraph ADAPTER["Adapter: satu-satunya lapisan dengan I/O"]
        direction LR
        UI["UI web TypeScript"]
        IDB[("IndexedDB")]
        BERKAS[("Berkas .tao dan .paket")]
        TRANSPORT["USB, LAN posko, kurir"]
    end

    CORE -->|"API murni: waktu dan ID diberikan sebagai argumen"| JEMBATAN
    WASM -->|"modul WebAssembly"| UI
    CLI -->|"perintah posko"| BERKAS
    UI --> IDB
    BERKAS -.->|"dibawa"| TRANSPORT
```

![Diagram tiga blok: Core, Jembatan, Adapter](docs/arsitektur.svg)

Penjelasan per lapisan dan alur sinkron ada di [`docs/ARSITEKTUR.md`](docs/ARSITEKTUR.md). Brief visual Social Preview ada di [`docs/brief-visual.md`](docs/brief-visual.md).

### Model data

| Atribut | Tipe CRDT | Alasan |
| --- | --- | --- |
| Kategori triase | Multi-Value Register | Penilaian serentak dipertahankan sebagai konflik yang terlihat |
| Status korban | Max-lattice | Status hanya bergerak maju |
| Lokasi, nama, catatan | LWW-Register dengan stempel HLC dan nomor replika | Atribut deskriptif |
| Penanda kelompok rentan | OR-Set (*add-wins*) | Penambahan dan penghapusan serentak tetap terlacak |
| Stok per (posko, barang) | PN-Counter | Penjumlahan komutatif |
| Permintaan logistik | OR-Set | Permintaan dapat dibuat dan ditutup dari titik mana pun |

### Sinkronisasi

1. **Jam.** Hybrid Logical Clock sebagai fungsi murni; adapter memberikan waktu fisik, core menjamin stempel monoton per replika walaupun jam perangkat mundur.
2. **Delta-state.** Setiap mutasi lokal menghasilkan delta yang digabung ke state lokal dan disimpan di log delta.
3. **Anti-entropi.** Perangkat penerima menulis ringkasan sinkron (konteks sebab-akibat); pengirim hanya mengemas delta yang belum tercakup ringkasan tersebut.
4. **Bundle berprioritas.** P0: setiap penilaian kategori triase dan perubahan pada korban berkategori sementara MERAH. P1: korban KUNING, korban berpenanda kelompok rentan, dan barang berawalan `AIR`, `OBAT`, atau `DARAH`. P2: data lain. Umur bundle 72, 48, dan 24 jam.
5. **Store-carry-forward.** Bila jumlah bundle melebihi kapasitas kurir, `evict` membuang bundle kedaluwarsa, lalu prioritas terendah, lalu yang tertua.
6. **Format.** Bundle dikodekan sebagai `TAO1` ‖ hash BLAKE3 ‖ CBOR. Bundle yang hash-nya tidak cocok ditolak tanpa mengubah state.

Alur pertukaran luring antara dua posko melalui kurir:

```mermaid
sequenceDiagram
    autonumber
    participant A as Perangkat Desa A
    participant K as Kurir (flashdisk atau LAN)
    participant B as Perangkat Desa B

    Note over A,B: Kedua perangkat mencatat tanpa jaringan
    A->>A: Catat operasi, stempel HLC, simpan delta di log
    B->>B: Catat operasi, stempel HLC, simpan delta di log

    B->>K: Ringkasan sinkron B (triage ringkasan-sinkron)
    K->>A: Serahkan ringkasan B
    A->>A: Pilih delta yang belum tercakup ringkasan B
    A->>A: Bungkus menjadi bundle P0, P1, P2, lalu evict bila melebihi kapasitas
    A->>K: Paket TAO1, hash BLAKE3, CBOR (triage ekspor)
    K->>B: Serahkan paket (triage impor)

    B->>B: Periksa batas ukuran dan hash BLAKE3
    alt Paket rusak atau melebihi 64 MiB
        B-->>K: Tolak paket, state tidak berubah
    else Paket valid
        B->>B: Lewati delta duplikat, tolak delta atas nama replika B
        B->>B: Join ke state, konflik kategori triase tetap terlihat
    end

    Note over A,B: Pertukaran dua arah membuat kedua state konvergen
```

### Alternatif yang dipertimbangkan

| Opsi | Kelebihan | Kekurangan | Keputusan |
| --- | --- | --- | --- |
| CRDT bertipe khusus domain | Semantik per atribut sesuai kebutuhan klinis; kode kecil dan dapat diaudit | Sifat join harus dibuktikan sendiri melalui pengujian properti | Dipilih |
| Pustaka JSON CRDT umum (Automerge, sejalan dengan L2) | Matang, memiliki inti Rust dan binding WASM | Semantik generik: tidak ada Multi-Value Register untuk triase atau lattice status secara bawaan; metadata lebih besar | Pembanding |
| Basis data terpusat dengan sinkronisasi saat daring | Sederhana | Tidak dapat menulis tanpa koneksi ke server; konflik diselesaikan diam-diam | Ditolak |

## Instalasi

Prasyarat: Rust 1.88 atau lebih baru (edisi 2024), serta Node.js 22 untuk antarmuka web.

```sh
cargo build --release -p triage-cli
# biner: target/release/triage
```

Antarmuka web membutuhkan target `wasm32-unknown-unknown` dan `wasm-bindgen-cli` dengan versi yang sama dengan dependensi `wasm-bindgen` (0.2.130):

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130 --locked
cd web
npm ci
npm run wasm
npm run build
```

## Penggunaan

### CLI posko

```sh
triage --berkas desa-a.tao init --replika 1
triage --berkas desa-b.tao init --replika 2

# Triase dengan algoritme START: laju napas 34 per menit menghasilkan MERAH
triage --berkas desa-a.tao triase CJ-0001 --start --laju-napas 34
# Kategori yang ditetapkan langsung oleh petugas
triage --berkas desa-b.tao triase CJ-0001 --kategori KUNING

triage --berkas desa-a.tao penanda CJ-0001 LANJUT_USIA
triage --berkas desa-a.tao lokasi CJ-0001 32.03.21.2001
triage --berkas desa-a.tao stok POSKO-A AIR_BERSIH_L --masuk 500
triage --berkas desa-a.tao permintaan POSKO-A OBAT_ORALIT 200

# Pertukaran: desa B memberi ringkasan, desa A menyiapkan paket untuk kurir
triage --berkas desa-b.tao ringkasan-sinkron --keluar b.ringkasan
triage --berkas desa-a.tao ekspor --ringkasan-peer b.ringkasan --kapasitas 10 --keluar a-ke-b.paket
triage --berkas desa-b.tao impor a-ke-b.paket

# Laporan pengkajian cepat
triage --berkas desa-b.tao laporan
triage --berkas desa-b.tao laporan --format csv
```

Pada `--start`, observasi hanya diwajibkan bila dibaca pada cabang START yang dilalui: korban yang berjalan atau tidak bernapas tidak memerlukan laju napas, dan laju napas di atas 30 atau nadi radial yang tidak teraba tidak memerlukan waktu pengisian kapiler. Mengimpor paket yang sama dua kali tidak mengubah state; keluaran `impor` menyebut jumlah bundle baru, bundle yang sudah dimiliki, dan bundle yang ditolak.

### Antarmuka web

Sajikan direktori `web/` dengan server berkas statis setelah `npm run build`, misalnya:

```sh
python3 -m http.server --directory web 8080
```

Buka `http://localhost:8080`. Halaman menyediakan formulir triase (kategori langsung atau START), formulir logistik, pertukaran ringkasan dan paket melalui berkas, ringkasan pengkajian cepat, daftar korban, dan unduhan CSV. Berkas paket dari CLI dan dari peramban memakai format yang sama.

## Pengujian

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo llvm-cov -p triage-core --fail-under-lines 85 --summary-only
cargo test -p triage-wasm --target wasm32-unknown-unknown   # memakai wasm-bindgen-test-runner

cd web
npm run typecheck
npm test            # Vitest dan fast-check, ambang cakupan 85% untuk src/domain
```

Pengujian berbasis properti (`crates/triage-core/tests/properti.rs`):

| ID | Properti |
| --- | --- |
| P1–P3 | Join komutatif, asosiatif, dan idempoten untuk setiap tipe CRDT dan `TriageState` |
| P4 | Konvergensi 3–5 replika dengan urutan kirim acak, duplikasi, dan penundaan |
| P5 | Penerapan seluruh delta berurutan setara dengan join state penuh |
| P6 | Pengodean bundle bolak-balik dan hash stabil |
| P7 | `evict` tidak melampaui kapasitas dan tidak mengusir P0 selama masih ada P1 atau P2 |
| P8 | HLC monoton per replika untuk masukan waktu apa pun, termasuk jam mundur |
| P9 | Nilai PN-Counter sama dengan total masuk dikurangi total keluar |
| P10 | Status korban tidak pernah turun setelah join |

Skenario Indonesia (`crates/triage-core/tests/skenario_indonesia.rs`, data fiktif): gempa darat dengan konflik triase dan triase ulang, banjir bandang dengan kurir berkapasitas 10 bundle, korban berpenanda kelompok rentan, tsunami pesisir dengan 500 operasi dari 4 posko yang tiba tidak berurutan setelah 72 jam luring, defisit logistik, bundle rusak, status yang tidak dapat mundur, dan ekspor CSV. Pengujian ujung ke ujung CLI (`crates/triage-cli/tests/alur_posko.rs`) menjalankan biner `triage` untuk pertukaran paket dua posko.

Alur CI ada di [`.github/workflows/ci.yml`](.github/workflows/ci.yml): matriks Ubuntu, Windows, dan macOS dengan Rust stabil, Ubuntu dengan Rust 1.88 (MSRV), uji WASM, uji web, dan unggahan cakupan ke Codecov. Antarmuka web diterbitkan ke GitHub Pages oleh [`.github/workflows/pages.yml`](.github/workflows/pages.yml). Dependabot memeriksa dependensi Cargo, npm, dan GitHub Actions setiap pekan.

## Batasan

- **Invarian global tidak dijamin.** CRDT menjamin konvergensi, tetapi tidak dapat mencegah stok negatif tanpa koordinasi. Defisit dilaporkan sebagai peringatan.
- **Nomor replika harus unik.** Dua perangkat dengan nomor replika yang sama merusak jaminan konvergensi.
- **Antarmuka web belum diuji di peramban nyata.** Pengujian otomatis mencakup lapisan domain TypeScript dan kontrak modul WASM di Node.js.
- **Belum divalidasi di lapangan.** Kebijakan prioritas dan algoritme START belum ditinjau oleh tenaga kesehatan atau BPBD.

### Batasan Teknis & Peta Jalan

Pada seri v1.x, payload belum dienkripsi dan antarmuka web belum memiliki Service Worker penuh. Keduanya keputusan lingkup rilis, bukan kelalaian.

Yang dijamin pada seri v1.x:

- **Integritas state melalui metadata kausal CRDT.** Setiap delta membawa titik sebab-akibat (nomor replika dan nomor urut). Delta yang sudah dimiliki tidak diterapkan ulang, delta yang mengaku berasal dari replika penerima ditolak, dan replika yang menerima himpunan delta yang sama mencapai state yang sama.
- **Deteksi kerusakan data.** Setiap bundle membawa hash BLAKE3; bundle yang hash-nya tidak cocok ditolak tanpa mengubah state.
- **Batas ukuran masukan.** Paket di atas 64 MiB dan ringkasan sinkron di atas 16 MiB ditolak sebelum diurai.

Yang belum dijamin pada seri v1.x:

- **Keaslian asal data.** Metadata kausal dan BLAKE3 tidak membuktikan siapa pengirim delta. Pihak yang mengubah paket dapat menghitung ulang hash, dan replika jahat dapat mengirim delta atas nama replika lain atau stempel waktu jauh di masa depan yang memenangkan register LWW.
- **Kerahasiaan.** Isi paket, berkas replika `*.tao`, dan IndexedDB dapat dibaca oleh siapa pun yang memegangnya.
- **Operasi luring penuh di peramban.** Halaman harus dimuat dari server lokal karena belum ada Service Worker.
- **Ukuran log.** Log delta tumbuh selama operasi berlangsung dan belum dipadatkan.

Peta jalan versi berikutnya:

1. Tanda tangan kriptografis Ed25519 per perangkat pada setiap delta, dengan daftar kunci perangkat yang diizinkan per operasi.
2. Enkripsi payload paket dan enkripsi saat diam untuk berkas replika serta IndexedDB.
3. Service Worker penuh sehingga antarmuka web dapat dipasang dan dibuka tanpa server.
4. Pemadatan log delta dan pengiriman state penuh untuk replika yang tertinggal jauh.

## Keamanan

Model ancaman dan cara melaporkan celah keamanan ada di [`SECURITY.md`](SECURITY.md).

## Sitasi

Metadata sitasi ada di [`CITATION.cff`](CITATION.cff) dan [`codemeta.json`](codemeta.json). Arsip Zenodo memiliki DOI konsep [10.5281/zenodo.25278115](https://doi.org/10.5281/zenodo.25278115) yang selalu merujuk ke versi terbaru, serta DOI khusus rilis v1.0.0 [10.5281/zenodo.25278116](https://doi.org/10.5281/zenodo.25278116).

## Lisensi

Hak cipta 2026 M. Badaruddin. Mulai versi 1.1.0, repositori ini memakai lisensi ganda:

| Cakupan | Lisensi | Berkas rujukan |
| --- | --- | --- |
| Kode Rust di `crates/` (inti, WebAssembly, CLI), antarmuka web (`web/`), konfigurasi, dan `.github/` | Apache License 2.0 | [`LICENSE`](LICENSE), [`NOTICE`](NOTICE) |
| `README.md`, dokumentasi dan diagram di `docs/`, serta skenario uji fiktif di `fixtures/` | CC BY 4.0 | [`LICENSE-CONTENT`](LICENSE-CONTENT) |
| Dependensi pihak ketiga (crate Rust di `Cargo.lock`, paket npm di `web/package-lock.json`) | Lisensi asli masing-masing | Berkas lisensi tiap dependensi |

Dependensi pihak ketiga tidak dilisensikan ulang di bawah CC BY 4.0 maupun Apache License 2.0. Arsip versi 1.0.0 di Zenodo dirilis seluruhnya di bawah Apache License 2.0.

# Arsitektur triage-air-offline

Dokumen ini merinci tiga lapisan repositori dan alur sinkronisasi luring. Ringkasannya ada di bagian Arsitektur pada [`README.md`](../README.md); catatan riset dan keputusan desain ada di halaman pelacak Notion: [triage-air-offline](https://salt-pisces-192.notion.site/43795901f67181599887d190886a27c9).

## Tiga lapisan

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

| Lapisan | Crate atau folder | Tanggung jawab | Aturan |
| --- | --- | --- | --- |
| Core Rust | `crates/triage-core` | Domain korban, algoritme START, CRDT, Hybrid Logical Clock, log delta, ringkasan sinkron, bundle berprioritas, format paket | Tanpa I/O, tanpa jam sistem, tanpa bilangan acak. Waktu fisik dan nomor replika diberikan sebagai argumen. |
| WASM Bridge dan CLI | `crates/triage-wasm`, `crates/triage-cli` | Mengubah tipe Rust menjadi API untuk peramban dan perintah untuk laptop posko | Tipis: hanya konversi tipe dan penanganan galat. Batas ukuran berkas masukan diperiksa sebelum dibaca. |
| Adapter | `web/`, berkas `.tao` dan `.paket` | Antarmuka pengguna, penyimpanan IndexedDB, penulisan berkas atomik, pemindahan paket lewat USB, LAN, atau kurir | Satu-satunya lapisan yang melakukan I/O. |

Arah ketergantungan hanya satu: Adapter memakai Jembatan, Jembatan memakai Core. Core tidak mengenal Jembatan maupun Adapter, sehingga seluruh logika sinkronisasi dapat diuji dengan proptest tanpa perangkat atau jaringan.

## Alur sinkronisasi delta CRDT luring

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

Keterangan langkah:

- **Ringkasan sinkron** adalah konteks sebab-akibat perangkat penerima: daftar delta yang sudah dimiliki per replika. Pengirim hanya mengemas delta di luar ringkasan itu.
- **Prioritas bundle:** P0 untuk penilaian kategori triase dan korban berkategori sementara MERAH; P1 untuk korban KUNING, korban berpenanda kelompok rentan (Pasal 55 ayat 2 UU 24/2007), dan barang berawalan `AIR`, `OBAT`, atau `DARAH`; P2 untuk data lain. Umur bundle 72, 48, dan 24 jam.
- **Evict** membuang bundle kedaluwarsa, lalu prioritas terendah, lalu yang tertua, sampai jumlah bundle sesuai kapasitas kurir.
- **Impor idempoten:** delta yang sudah ada dilewati, sehingga paket yang sama boleh tiba dua kali atau tidak berurutan. Delta yang memakai nomor replika perangkat penerima tetapi tidak ada di lognya ditolak.
- **Konflik triase** tidak diselesaikan otomatis. Multi-Value Register menyimpan semua penilaian serentak, dan antarmuka memakai kategori paling mendesak sebagai nilai sementara sampai petugas medis menilai ulang.

## Batasan

Metadata kausal menjamin konvergensi dan deteksi duplikat, tetapi tidak membuktikan keaslian pengirim. Hash BLAKE3 hanya mendeteksi kerusakan. Tanda tangan Ed25519 per perangkat, enkripsi payload, dan Service Worker penuh dijadwalkan untuk v1.1; rinciannya ada di bagian "Batasan Teknis v1.0 & Peta Jalan v1.1" pada README dan [`SECURITY.md`](../SECURITY.md).

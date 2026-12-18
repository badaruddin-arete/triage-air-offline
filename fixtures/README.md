# Data uji

Seluruh data di folder ini fiktif. Nama desa, kode wilayah, ID kartu, dan jumlah barang dibuat
untuk pengujian dan tidak menggambarkan kejadian bencana nyata. Kode lokasi berformat kode wilayah
(misalnya `32.03.21.2001`) bersifat ilustratif dan tidak merepresentasikan catatan korban maupun desa nyata.

| Berkas | Skenario | Dipakai oleh |
| --- | --- | --- |
| `gempa-darat.json` | Dua tim SAR menilai korban yang sama dengan kategori berbeda | `crates/triage-core/tests/skenario_indonesia.rs` |
| `banjir-bandang.json` | Dua posko desa mencatat korban dan permintaan logistik sebelum kurir berangkat | `crates/triage-core/tests/skenario_indonesia.rs`, uji CLI |

Format: larik JSON berisi objek `{ "replika": <u32>, "waktu_ms": <u64>, "operasi": <Operasi> }`,
dengan `Operasi` mengikuti serialisasi serde enum `triage_core::state::Operasi`.

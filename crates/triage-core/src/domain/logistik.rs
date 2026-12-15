use serde::{Deserialize, Serialize};

/// Kunci stok: (kode posko, kode barang). Kode barang berupa teks seperti `AIR_BERSIH_L`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct KunciStok {
    pub posko: String,
    pub barang: String,
}

/// Item permintaan kebutuhan dasar dari sebuah posko (Pasal 53 UU 24/2007).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Permintaan {
    pub posko: String,
    pub barang: String,
    pub jumlah: u64,
}

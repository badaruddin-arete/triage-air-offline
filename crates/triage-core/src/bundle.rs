//! Bundle berprioritas untuk kanal store-carry-forward.
//!
//! Format biner: `TAO1` (4 bait) ‖ BLAKE3(muatan) (32 bait) ‖ muatan CBOR.
//! Muatan diserialisasi dari struktur yang seluruh petanya berupa `BTreeMap`, sehingga bait
//! yang dihasilkan deterministik untuk nilai yang sama.

use std::cmp::{Ordering, Reverse};
use std::collections::BTreeSet;
use std::fmt;

use serde::{Deserialize, Serialize};

use crate::domain::KategoriTriase;
use crate::state::TriageState;
use crate::sync::Delta;

pub const MAGIC: &[u8; 4] = b"TAO1";
/// Ukuran maksimum paket yang dibuka. Paket dari kurir tidak tepercaya; batas ini mencegah
/// berkas berukuran besar menghabiskan memori perangkat posko.
pub const BATAS_UKURAN_PAKET: usize = 64 * 1024 * 1024;
const PANJANG_HASH: usize = 32;

/// Kelas prioritas. Urutan `Ord`: P0 paling didahulukan.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Prioritas {
    /// Korban MERAH dan setiap perubahan kategori triase.
    P0,
    /// Korban KUNING, korban kelompok rentan, dan logistik kritis.
    P1,
    /// Data rutin.
    P2,
}

impl fmt::Display for Prioritas {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::P0 => "P0",
            Self::P1 => "P1",
            Self::P2 => "P2",
        })
    }
}

/// Kebijakan prioritas yang dapat diatur per operasi tanggap darurat.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KebijakanPrioritas {
    /// Awalan kode barang yang dianggap logistik kritis.
    pub awalan_barang_kritis: BTreeSet<String>,
    /// Umur bundle (milidetik) untuk P0, P1, P2.
    pub ttl_ms: [u64; 3],
}

const JAM_MS: u64 = 3_600_000;

impl Default for KebijakanPrioritas {
    fn default() -> Self {
        Self {
            awalan_barang_kritis: ["AIR", "OBAT", "DARAH"].map(String::from).into(),
            ttl_ms: [72 * JAM_MS, 48 * JAM_MS, 24 * JAM_MS],
        }
    }
}

impl KebijakanPrioritas {
    fn barang_kritis(&self, barang: &str) -> bool {
        self.awalan_barang_kritis
            .iter()
            .any(|awalan| barang.starts_with(awalan.as_str()))
    }

    #[must_use]
    pub const fn ttl(&self, p: Prioritas) -> u64 {
        match p {
            Prioritas::P0 => self.ttl_ms[0],
            Prioritas::P1 => self.ttl_ms[1],
            Prioritas::P2 => self.ttl_ms[2],
        }
    }
}

/// Menentukan prioritas sebuah delta dengan melihat state replika pengirim saat bundle dibuat.
#[must_use]
pub fn tentukan_prioritas(
    delta: &TriageState,
    state: &TriageState,
    kebijakan: &KebijakanPrioritas,
) -> Prioritas {
    let mut hasil = Prioritas::P2;
    for (id, perubahan) in &delta.korban {
        if !perubahan.kategori.kosong() {
            return Prioritas::P0;
        }
        let rekaman = state.korban.get(id).unwrap_or(perubahan);
        match rekaman.kategori_sementara() {
            Some(KategoriTriase::Merah) => return Prioritas::P0,
            Some(KategoriTriase::Kuning) => hasil = Prioritas::P1,
            _ if rekaman.rentan() || perubahan.rentan() => hasil = Prioritas::P1,
            _ => {}
        }
    }
    let stok_kritis = delta
        .stok
        .keys()
        .any(|k| kebijakan.barang_kritis(&k.barang));
    let permintaan_kritis = delta
        .permintaan
        .elemen()
        .any(|p| kebijakan.barang_kritis(&p.barang));
    if stok_kritis || permintaan_kritis {
        hasil = Prioritas::P1;
    }
    hasil
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bundle {
    pub prioritas: Prioritas,
    pub dibuat_ms: u64,
    pub kedaluwarsa_ms: u64,
    pub delta: Delta,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GalatBundle {
    TerlaluPendek,
    MagicSalah,
    HashTidakCocok,
    TerlaluBesar(usize),
    Cbor(String),
}

impl fmt::Display for GalatBundle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TerlaluPendek => f.write_str("bundle terlalu pendek"),
            Self::MagicSalah => f.write_str("penanda format bundle tidak dikenal"),
            Self::HashTidakCocok => f.write_str("hash BLAKE3 bundle tidak cocok; bundle rusak"),
            Self::TerlaluBesar(ukuran) => write!(
                f,
                "paket berukuran {ukuran} bait melebihi batas {BATAS_UKURAN_PAKET} bait"
            ),
            Self::Cbor(pesan) => write!(f, "muatan CBOR tidak valid: {pesan}"),
        }
    }
}

impl std::error::Error for GalatBundle {}

impl Bundle {
    /// Membungkus delta dengan prioritas dan TTL menurut kebijakan.
    #[must_use]
    pub fn baru(delta: Delta, state: &TriageState, kebijakan: &KebijakanPrioritas) -> Self {
        let prioritas = tentukan_prioritas(&delta.isi, state, kebijakan);
        let dibuat_ms = delta.stempel.waktu_ms;
        Self {
            prioritas,
            dibuat_ms,
            kedaluwarsa_ms: dibuat_ms.saturating_add(kebijakan.ttl(prioritas)),
            delta,
        }
    }

    /// # Errors
    /// Mengembalikan [`GalatBundle::Cbor`] bila serialisasi gagal.
    pub fn encode(&self) -> Result<Vec<u8>, GalatBundle> {
        let mut muatan = Vec::new();
        ciborium::into_writer(self, &mut muatan).map_err(|e| GalatBundle::Cbor(e.to_string()))?;
        let mut keluaran = Vec::with_capacity(MAGIC.len() + PANJANG_HASH + muatan.len());
        keluaran.extend_from_slice(MAGIC);
        keluaran.extend_from_slice(blake3::hash(&muatan).as_bytes());
        keluaran.extend_from_slice(&muatan);
        Ok(keluaran)
    }

    /// # Errors
    /// Menolak bait yang terlalu pendek, berpenanda format lain, ber-hash salah, atau CBOR rusak.
    pub fn decode(bait: &[u8]) -> Result<Self, GalatBundle> {
        let kepala = MAGIC.len() + PANJANG_HASH;
        if bait.len() < kepala {
            return Err(GalatBundle::TerlaluPendek);
        }
        let (magic, sisa) = bait.split_at(MAGIC.len());
        if magic != MAGIC {
            return Err(GalatBundle::MagicSalah);
        }
        let (hash, muatan) = sisa.split_at(PANJANG_HASH);
        if blake3::hash(muatan).as_bytes().as_slice() != hash {
            return Err(GalatBundle::HashTidakCocok);
        }
        ciborium::from_reader(muatan).map_err(|e| GalatBundle::Cbor(e.to_string()))
    }

    #[must_use]
    pub fn kedaluwarsa(&self, sekarang_ms: u64) -> bool {
        sekarang_ms >= self.kedaluwarsa_ms
    }

    /// Urutan kirim: prioritas tertinggi dulu, lalu yang lebih tua dulu, lalu ID delta.
    fn urutan_kirim(&self, lain: &Self) -> Ordering {
        (self.prioritas, self.dibuat_ms, self.delta.id).cmp(&(
            lain.prioritas,
            lain.dibuat_ms,
            lain.delta.id,
        ))
    }
}

/// Hasil pengusiran buffer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HasilEvict {
    /// Bundle yang disimpan, dalam urutan kirim.
    pub simpan: Vec<Bundle>,
    pub buang: Vec<Bundle>,
}

/// Menjaga buffer kurir tetap dalam `kapasitas`.
///
/// Urutan pembuangan: bundle kedaluwarsa, lalu prioritas terendah, lalu yang tertua.
#[must_use]
pub fn evict(buffer: Vec<Bundle>, kapasitas: usize, sekarang_ms: u64) -> HasilEvict {
    let (mut hidup, mut buang): (Vec<Bundle>, Vec<Bundle>) = buffer
        .into_iter()
        .partition(|b| !b.kedaluwarsa(sekarang_ms));
    hidup.sort_by_key(|b| (b.prioritas, Reverse(b.dibuat_ms), b.delta.id));
    if hidup.len() > kapasitas {
        buang.extend(hidup.split_off(kapasitas));
    }
    hidup.sort_by(Bundle::urutan_kirim);
    HasilEvict {
        simpan: hidup,
        buang,
    }
}

/// Mengemas beberapa bundle menjadi satu paket: larik CBOR berisi string bait bundle.
///
/// # Errors
/// Mengembalikan galat bila salah satu bundle gagal diserialisasi.
pub fn encode_paket(bundle: &[Bundle]) -> Result<Vec<u8>, GalatBundle> {
    let isi = bundle
        .iter()
        .map(|b| b.encode().map(ciborium::Value::Bytes))
        .collect::<Result<Vec<_>, _>>()?;
    let mut keluaran = Vec::new();
    ciborium::into_writer(&ciborium::Value::Array(isi), &mut keluaran)
        .map_err(|e| GalatBundle::Cbor(e.to_string()))?;
    Ok(keluaran)
}

/// Hasil membuka paket: bundle valid dan galat per bundle yang ditolak.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IsiPaket {
    pub bundle: Vec<Bundle>,
    pub ditolak: Vec<GalatBundle>,
}

/// Membuka paket. Bundle rusak ditolak satu per satu tanpa menggagalkan bundle lain.
///
/// # Errors
/// Mengembalikan galat bila paket melebihi [`BATAS_UKURAN_PAKET`] atau kerangkanya bukan
/// larik CBOR.
pub fn decode_paket(bait: &[u8]) -> Result<IsiPaket, GalatBundle> {
    if bait.len() > BATAS_UKURAN_PAKET {
        return Err(GalatBundle::TerlaluBesar(bait.len()));
    }
    let nilai: ciborium::Value =
        ciborium::from_reader(bait).map_err(|e| GalatBundle::Cbor(e.to_string()))?;
    let ciborium::Value::Array(isi) = nilai else {
        return Err(GalatBundle::Cbor("paket harus berupa larik".to_owned()));
    };
    let mut hasil = IsiPaket {
        bundle: Vec::new(),
        ditolak: Vec::new(),
    };
    for item in isi {
        match item {
            ciborium::Value::Bytes(b) => match Bundle::decode(&b) {
                Ok(bundle) => hasil.bundle.push(bundle),
                Err(e) => hasil.ditolak.push(e),
            },
            _ => hasil
                .ditolak
                .push(GalatBundle::Cbor("item paket bukan string bait".to_owned())),
        }
    }
    Ok(hasil)
}

/// Mengurutkan bundle menurut urutan kirim.
#[must_use]
pub fn urutkan_kirim(mut buffer: Vec<Bundle>) -> Vec<Bundle> {
    buffer.sort_by(Bundle::urutan_kirim);
    buffer
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn galat_dapat_dibaca() {
        assert_eq!(
            GalatBundle::TerlaluPendek.to_string(),
            "bundle terlalu pendek"
        );
        assert!(GalatBundle::MagicSalah.to_string().contains("format"));
        assert!(GalatBundle::HashTidakCocok.to_string().contains("BLAKE3"));
        assert!(GalatBundle::Cbor("x".into()).to_string().contains("CBOR"));
        assert_eq!(Prioritas::P1.to_string(), "P1");
    }

    #[test]
    fn paket_bukan_larik_ditolak() {
        let mut bait = Vec::new();
        ciborium::into_writer(&ciborium::Value::Integer(5.into()), &mut bait).unwrap();
        assert!(decode_paket(&bait).is_err());
        assert!(decode_paket(&[0xff]).is_err());
        let mut campur = Vec::new();
        ciborium::into_writer(
            &ciborium::Value::Array(vec![ciborium::Value::Integer(1.into())]),
            &mut campur,
        )
        .unwrap();
        assert_eq!(decode_paket(&campur).unwrap().ditolak.len(), 1);
    }

    #[test]
    fn paket_melebihi_batas_ditolak_sebelum_diurai() {
        let besar = vec![0_u8; BATAS_UKURAN_PAKET + 1];
        assert_eq!(
            decode_paket(&besar),
            Err(GalatBundle::TerlaluBesar(BATAS_UKURAN_PAKET + 1))
        );
    }

    #[test]
    fn bait_pendek_dan_magic_salah_ditolak() {
        assert_eq!(Bundle::decode(b"TAO"), Err(GalatBundle::TerlaluPendek));
        let mut palsu = vec![0_u8; 40];
        palsu[..4].copy_from_slice(b"XXXX");
        assert_eq!(Bundle::decode(&palsu), Err(GalatBundle::MagicSalah));
        let mut cbor_rusak = Vec::from(*MAGIC);
        cbor_rusak.extend_from_slice(blake3::hash(&[0xff]).as_bytes());
        cbor_rusak.push(0xff);
        assert!(matches!(
            Bundle::decode(&cbor_rusak),
            Err(GalatBundle::Cbor(_))
        ));
    }
}

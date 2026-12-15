use std::collections::BTreeSet;
use std::fmt;

use serde::{Deserialize, Serialize};

use super::KategoriTriase;
use crate::crdt::{Lattice, LwwRegister, MaxLattice, MvRegister, OrSet};

/// ID kartu triase fisik. Data identitas kependudukan (NIK) sengaja tidak disimpan.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct IdKartu(pub String);

impl fmt::Display for IdKartu {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Kode wilayah administrasi (misalnya kode desa/kelurahan) sebagai teks bebas.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct KodeWilayah(pub String);

/// Tahap penanganan korban mengikuti urutan Pasal 52 UU 24/2007 (pencarian dan penyelamatan,
/// pertolongan darurat, evakuasi) yang diperluas dengan rujukan. Hanya dapat bergerak maju.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum StatusKorban {
    #[serde(rename = "DITEMUKAN")]
    Ditemukan,
    #[serde(rename = "DIEVAKUASI")]
    Dievakuasi,
    #[serde(rename = "DIRAWAT")]
    Dirawat,
    #[serde(rename = "DIRUJUK")]
    Dirujuk,
}

impl StatusKorban {
    pub const SEMUA: [Self; 4] = [
        Self::Ditemukan,
        Self::Dievakuasi,
        Self::Dirawat,
        Self::Dirujuk,
    ];

    #[must_use]
    pub const fn kode(self) -> &'static str {
        match self {
            Self::Ditemukan => "DITEMUKAN",
            Self::Dievakuasi => "DIEVAKUASI",
            Self::Dirawat => "DIRAWAT",
            Self::Dirujuk => "DIRUJUK",
        }
    }

    #[must_use]
    pub fn dari_kode(kode: &str) -> Option<Self> {
        Self::SEMUA
            .into_iter()
            .find(|s| s.kode().eq_ignore_ascii_case(kode.trim()))
    }
}

/// Kelompok rentan menurut Pasal 55 ayat (2) UU 24/2007.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum PenandaRentan {
    #[serde(rename = "BAYI_BALITA_ANAK")]
    BayiBalitaAnak,
    #[serde(rename = "HAMIL_MENYUSUI")]
    HamilMenyusui,
    #[serde(rename = "DISABILITAS")]
    Disabilitas,
    #[serde(rename = "LANJUT_USIA")]
    LanjutUsia,
}

impl PenandaRentan {
    pub const SEMUA: [Self; 4] = [
        Self::BayiBalitaAnak,
        Self::HamilMenyusui,
        Self::Disabilitas,
        Self::LanjutUsia,
    ];

    #[must_use]
    pub const fn kode(self) -> &'static str {
        match self {
            Self::BayiBalitaAnak => "BAYI_BALITA_ANAK",
            Self::HamilMenyusui => "HAMIL_MENYUSUI",
            Self::Disabilitas => "DISABILITAS",
            Self::LanjutUsia => "LANJUT_USIA",
        }
    }

    #[must_use]
    pub fn dari_kode(kode: &str) -> Option<Self> {
        Self::SEMUA
            .into_iter()
            .find(|p| p.kode().eq_ignore_ascii_case(kode.trim()))
    }
}

/// Rekaman satu korban; setiap atribut adalah CRDT dengan semantik yang sesuai.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Korban {
    pub kategori: MvRegister<KategoriTriase>,
    pub status: MaxLattice<StatusKorban>,
    pub lokasi: LwwRegister<KodeWilayah>,
    pub nama: LwwRegister<String>,
    pub catatan: LwwRegister<String>,
    pub penanda: OrSet<PenandaRentan>,
}

impl Korban {
    /// Kategori yang dipakai sementara: prioritas penanganan tertinggi di antara penilaian
    /// yang hidup (MERAH → KUNING → HIJAU → HITAM).
    #[must_use]
    pub fn kategori_sementara(&self) -> Option<KategoriTriase> {
        self.kategori.nilai().into_iter().next().copied()
    }

    /// Benar bila terdapat lebih dari satu penilaian triase yang belum diselesaikan.
    #[must_use]
    pub fn konflik_triase(&self) -> bool {
        self.kategori.nilai().len() > 1
    }

    #[must_use]
    pub fn penilaian(&self) -> BTreeSet<KategoriTriase> {
        self.kategori.nilai().into_iter().copied().collect()
    }

    #[must_use]
    pub fn rentan(&self) -> bool {
        !self.penanda.kosong()
    }
}

impl Lattice for Korban {
    fn join_mut(&mut self, lain: &Self) {
        self.kategori.join_mut(&lain.kategori);
        self.status.join_mut(&lain.status);
        self.lokasi.join_mut(&lain.lokasi);
        self.nama.join_mut(&lain.nama);
        self.catatan.join_mut(&lain.catatan);
        self.penanda.join_mut(&lain.penanda);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kode_status_dan_penanda() {
        for s in StatusKorban::SEMUA {
            assert_eq!(StatusKorban::dari_kode(s.kode()), Some(s));
        }
        for p in PenandaRentan::SEMUA {
            assert_eq!(PenandaRentan::dari_kode(&p.kode().to_lowercase()), Some(p));
        }
        assert_eq!(StatusKorban::dari_kode("HILANG"), None);
        assert_eq!(IdKartu("JTM-001".into()).to_string(), "JTM-001");
    }
}

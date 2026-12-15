//! Komposisi seluruh CRDT menjadi satu state replika, beserta mutator delta.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::clock::{Hlc, ReplikaId};
use crate::crdt::{Lattice, LwwRegister, MaxLattice, OrSet, PnCounter};
use crate::domain::{
    IdKartu, KategoriTriase, KodeWilayah, Korban, KunciStok, PenandaRentan, Permintaan,
    StatusKorban,
};

/// State lengkap satu replika. Juga dipakai sebagai bentuk delta.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct TriageState {
    pub korban: BTreeMap<IdKartu, Korban>,
    pub stok: BTreeMap<KunciStok, PnCounter>,
    pub permintaan: OrSet<Permintaan>,
}

/// Mutasi yang dapat dicatat petugas.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Operasi {
    NilaiTriase {
        id: IdKartu,
        kategori: KategoriTriase,
    },
    UbahStatus {
        id: IdKartu,
        status: StatusKorban,
    },
    AturLokasi {
        id: IdKartu,
        lokasi: KodeWilayah,
    },
    AturNama {
        id: IdKartu,
        nama: String,
    },
    AturCatatan {
        id: IdKartu,
        catatan: String,
    },
    TambahPenanda {
        id: IdKartu,
        penanda: PenandaRentan,
    },
    HapusPenanda {
        id: IdKartu,
        penanda: PenandaRentan,
    },
    StokMasuk {
        kunci: KunciStok,
        jumlah: u64,
    },
    StokKeluar {
        kunci: KunciStok,
        jumlah: u64,
    },
    AjukanPermintaan(Permintaan),
    TutupPermintaan(Permintaan),
}

/// Stok yang nilai bersihnya negatif akibat pengeluaran serentak.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Defisit {
    pub kunci: KunciStok,
    pub nilai: i128,
}

impl TriageState {
    /// Menghitung delta dari `operasi` terhadap state saat ini, tanpa mengubah state.
    #[must_use]
    pub fn delta(&self, replika: ReplikaId, stempel: Hlc, operasi: &Operasi) -> Self {
        let kosong = Korban::default();
        let korban_dari = |id: &IdKartu| self.korban.get(id).unwrap_or(&kosong);
        let satu_korban = |id: &IdKartu, k: Korban| Self {
            korban: BTreeMap::from([(id.clone(), k)]),
            ..Self::default()
        };
        match operasi {
            Operasi::NilaiTriase { id, kategori } => satu_korban(
                id,
                Korban {
                    kategori: korban_dari(id).kategori.tulis(replika, *kategori),
                    ..Korban::default()
                },
            ),
            Operasi::UbahStatus { id, status } => satu_korban(
                id,
                Korban {
                    status: MaxLattice::dari(*status),
                    ..Korban::default()
                },
            ),
            Operasi::AturLokasi { id, lokasi } => satu_korban(
                id,
                Korban {
                    lokasi: LwwRegister::tulis(stempel, lokasi.clone()),
                    ..Korban::default()
                },
            ),
            Operasi::AturNama { id, nama } => satu_korban(
                id,
                Korban {
                    nama: LwwRegister::tulis(stempel, nama.clone()),
                    ..Korban::default()
                },
            ),
            Operasi::AturCatatan { id, catatan } => satu_korban(
                id,
                Korban {
                    catatan: LwwRegister::tulis(stempel, catatan.clone()),
                    ..Korban::default()
                },
            ),
            Operasi::TambahPenanda { id, penanda } => satu_korban(
                id,
                Korban {
                    penanda: korban_dari(id).penanda.tambah(replika, *penanda),
                    ..Korban::default()
                },
            ),
            Operasi::HapusPenanda { id, penanda } => satu_korban(
                id,
                Korban {
                    penanda: korban_dari(id).penanda.hapus(penanda),
                    ..Korban::default()
                },
            ),
            Operasi::StokMasuk { kunci, jumlah } => Self {
                stok: BTreeMap::from([(
                    kunci.clone(),
                    self.stok_dari(kunci).tambah(replika, *jumlah),
                )]),
                ..Self::default()
            },
            Operasi::StokKeluar { kunci, jumlah } => Self {
                stok: BTreeMap::from([(
                    kunci.clone(),
                    self.stok_dari(kunci).kurang(replika, *jumlah),
                )]),
                ..Self::default()
            },
            Operasi::AjukanPermintaan(p) => Self {
                permintaan: self.permintaan.tambah(replika, p.clone()),
                ..Self::default()
            },
            Operasi::TutupPermintaan(p) => Self {
                permintaan: self.permintaan.hapus(p),
                ..Self::default()
            },
        }
    }

    fn stok_dari(&self, kunci: &KunciStok) -> PnCounter {
        self.stok.get(kunci).cloned().unwrap_or_default()
    }

    /// Nilai stok bersih untuk satu kunci (0 bila belum pernah dicatat).
    #[must_use]
    pub fn stok(&self, kunci: &KunciStok) -> i128 {
        self.stok.get(kunci).map_or(0, PnCounter::nilai)
    }

    /// Daftar stok bernilai negatif. Dilaporkan sebagai peringatan, bukan galat, karena CRDT
    /// tidak dapat mencegah pengeluaran serentak tanpa koordinasi.
    #[must_use]
    pub fn defisit(&self) -> Vec<Defisit> {
        self.stok
            .iter()
            .filter(|(_, c)| c.nilai() < 0)
            .map(|(k, c)| Defisit {
                kunci: k.clone(),
                nilai: c.nilai(),
            })
            .collect()
    }
}

impl Lattice for TriageState {
    fn join_mut(&mut self, lain: &Self) {
        self.korban.join_mut(&lain.korban);
        self.stok.join_mut(&lain.stok);
        self.permintaan.join_mut(&lain.permintaan);
    }
}

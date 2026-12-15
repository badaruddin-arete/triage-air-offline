use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::Lattice;
use crate::clock::ReplikaId;

/// Pencacah positif-negatif. Setiap replika menyimpan total masuk dan total keluar miliknya;
/// join mengambil maksimum per replika, sehingga urutan terima tidak memengaruhi nilai.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct PnCounter {
    masuk: BTreeMap<ReplikaId, u64>,
    keluar: BTreeMap<ReplikaId, u64>,
}

impl PnCounter {
    /// Delta penambahan `jumlah` oleh `replika`.
    #[must_use]
    pub fn tambah(&self, replika: ReplikaId, jumlah: u64) -> Self {
        let total = self
            .masuk
            .get(&replika)
            .copied()
            .unwrap_or(0)
            .saturating_add(jumlah);
        Self {
            masuk: BTreeMap::from([(replika, total)]),
            keluar: BTreeMap::new(),
        }
    }

    /// Delta pengurangan `jumlah` oleh `replika`.
    #[must_use]
    pub fn kurang(&self, replika: ReplikaId, jumlah: u64) -> Self {
        let total = self
            .keluar
            .get(&replika)
            .copied()
            .unwrap_or(0)
            .saturating_add(jumlah);
        Self {
            masuk: BTreeMap::new(),
            keluar: BTreeMap::from([(replika, total)]),
        }
    }

    /// Nilai bersih. Dapat negatif bila pengeluaran serentak melebihi stok.
    #[must_use]
    pub fn nilai(&self) -> i128 {
        let masuk: i128 = self.masuk.values().map(|v| i128::from(*v)).sum();
        let keluar: i128 = self.keluar.values().map(|v| i128::from(*v)).sum();
        masuk - keluar
    }
}

impl Lattice for PnCounter {
    fn join_mut(&mut self, lain: &Self) {
        for (sisi, sisi_lain) in [
            (&mut self.masuk, &lain.masuk),
            (&mut self.keluar, &lain.keluar),
        ] {
            for (r, v) in sisi_lain {
                let e = sisi.entry(*r).or_insert(0);
                *e = (*e).max(*v);
            }
        }
    }
}

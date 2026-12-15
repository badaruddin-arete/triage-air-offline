use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use super::{Dot, KonteksKausal, Lattice, dot::join_dot};
use crate::clock::ReplikaId;

/// Multi-Value Register berbasis dot.
///
/// Penulisan serentak dari replika berbeda yang belum saling melihat dipertahankan semuanya.
/// Penulisan yang sudah melihat penulisan lain menggantikannya. Dipakai untuk kategori triase,
/// karena perbedaan penilaian klinis harus terlihat, bukan diselesaikan diam-diam.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct MvRegister<T> {
    entri: BTreeMap<Dot, T>,
    konteks: KonteksKausal,
}

impl<T> Default for MvRegister<T> {
    fn default() -> Self {
        Self {
            entri: BTreeMap::new(),
            konteks: KonteksKausal::default(),
        }
    }
}

impl<T: Ord + Clone> MvRegister<T> {
    /// Delta penulisan `nilai` oleh `replika`, menggantikan semua nilai yang sudah terlihat.
    #[must_use]
    pub fn tulis(&self, replika: ReplikaId, nilai: T) -> Self {
        let dot = self.konteks.dot_berikut(replika);
        let mut konteks: KonteksKausal = self.entri.keys().copied().collect();
        konteks.tambah(dot);
        Self {
            entri: BTreeMap::from([(dot, nilai)]),
            konteks,
        }
    }

    /// Nilai-nilai yang hidup, tanpa duplikat, terurut.
    #[must_use]
    pub fn nilai(&self) -> BTreeSet<&T> {
        self.entri.values().collect()
    }

    #[must_use]
    pub fn kosong(&self) -> bool {
        self.entri.is_empty()
    }
}

impl<T: Ord + Clone> Lattice for MvRegister<T> {
    fn join_mut(&mut self, lain: &Self) {
        let milik: BTreeSet<Dot> = self.entri.keys().copied().collect();
        let milik_lain: BTreeSet<Dot> = lain.entri.keys().copied().collect();
        let bertahan = join_dot(&milik, &self.konteks, &milik_lain, &lain.konteks);
        let mut entri = BTreeMap::new();
        for dot in bertahan {
            if let Some(v) = self.entri.get(&dot).or_else(|| lain.entri.get(&dot)) {
                entri.insert(dot, v.clone());
            }
        }
        self.entri = entri;
        self.konteks.gabung(&lain.konteks);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn penulisan_serentak_dipertahankan_lalu_ditimpa() {
        let awal = MvRegister::<u8>::default();
        let a = awal.join(&awal.tulis(ReplikaId(1), 1));
        let b = awal.join(&awal.tulis(ReplikaId(2), 2));
        let gabung = a.join(&b);
        assert_eq!(gabung.nilai().len(), 2);

        let selesai = gabung.join(&gabung.tulis(ReplikaId(1), 3));
        assert_eq!(
            selesai.nilai().into_iter().copied().collect::<Vec<_>>(),
            vec![3]
        );
        assert_eq!(selesai.join(&b), selesai);
    }
}

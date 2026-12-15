use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use super::{Dot, KonteksKausal, Lattice, dot::join_dot};
use crate::clock::ReplikaId;

/// Observed-Remove Set berbasis dot (add-wins).
///
/// Penghapusan hanya menghapus penambahan yang sudah terlihat; penambahan serentak yang belum
/// terlihat tetap hidup.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct OrSet<T: Ord> {
    entri: BTreeMap<T, BTreeSet<Dot>>,
    konteks: KonteksKausal,
}

impl<T: Ord> Default for OrSet<T> {
    fn default() -> Self {
        Self {
            entri: BTreeMap::new(),
            konteks: KonteksKausal::default(),
        }
    }
}

impl<T: Ord + Clone> OrSet<T> {
    #[must_use]
    pub fn tambah(&self, replika: ReplikaId, elemen: T) -> Self {
        let dot = self.konteks.dot_berikut(replika);
        let mut konteks: KonteksKausal = self
            .entri
            .get(&elemen)
            .map(|d| d.iter().copied().collect())
            .unwrap_or_default();
        konteks.tambah(dot);
        Self {
            entri: BTreeMap::from([(elemen, BTreeSet::from([dot]))]),
            konteks,
        }
    }

    #[must_use]
    pub fn hapus(&self, elemen: &T) -> Self {
        Self {
            entri: BTreeMap::new(),
            konteks: self
                .entri
                .get(elemen)
                .map(|d| d.iter().copied().collect())
                .unwrap_or_default(),
        }
    }

    #[must_use]
    pub fn berisi(&self, elemen: &T) -> bool {
        self.entri.contains_key(elemen)
    }

    pub fn elemen(&self) -> impl Iterator<Item = &T> {
        self.entri.keys()
    }

    #[must_use]
    pub fn jumlah(&self) -> usize {
        self.entri.len()
    }

    #[must_use]
    pub fn kosong(&self) -> bool {
        self.entri.is_empty()
    }

    /// Benar bila state ini tidak membawa perubahan apa pun (delta kosong).
    #[must_use]
    pub fn tanpa_perubahan(&self) -> bool {
        self.entri.is_empty() && self.konteks.kosong()
    }
}

impl<T: Ord + Clone> Lattice for OrSet<T> {
    fn join_mut(&mut self, lain: &Self) {
        let kosong = BTreeSet::new();
        let kunci: BTreeSet<T> = self
            .entri
            .keys()
            .chain(lain.entri.keys())
            .cloned()
            .collect();
        let mut entri = BTreeMap::new();
        for k in kunci {
            let milik = self.entri.get(&k).unwrap_or(&kosong);
            let milik_lain = lain.entri.get(&k).unwrap_or(&kosong);
            let dots = join_dot(milik, &self.konteks, milik_lain, &lain.konteks);
            if !dots.is_empty() {
                entri.insert(k, dots);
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
    fn tambah_menang_atas_hapus_serentak() {
        let awal = OrSet::<u8>::default();
        let a = awal.join(&awal.tambah(ReplikaId(1), 7));
        let dihapus = a.join(&a.hapus(&7));
        let ditambah_lagi = a.join(&a.tambah(ReplikaId(2), 7));
        let gabung = dihapus.join(&ditambah_lagi);
        assert!(gabung.berisi(&7));
        assert!(!dihapus.berisi(&7));
        assert_eq!(gabung.jumlah(), 1);
        assert!(!gabung.kosong());
        assert!(awal.tanpa_perubahan());
        assert!(a.hapus(&99).tanpa_perubahan());
    }
}

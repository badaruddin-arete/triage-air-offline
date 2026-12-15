use serde::{Deserialize, Serialize};

use super::Lattice;
use crate::clock::Hlc;

/// Last-Writer-Wins Register dengan stempel HLC.
///
/// Dipakai untuk atribut deskriptif (lokasi, nama, catatan) yang boleh ditimpa. Bila dua
/// penulisan memiliki stempel identik, nilai yang lebih besar menurut `Ord` dipilih agar
/// hasil join tetap deterministik.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct LwwRegister<T> {
    isi: Option<(Hlc, T)>,
}

impl<T> Default for LwwRegister<T> {
    fn default() -> Self {
        Self { isi: None }
    }
}

impl<T: Ord + Clone> LwwRegister<T> {
    /// Delta penulisan nilai baru.
    #[must_use]
    pub fn tulis(stempel: Hlc, nilai: T) -> Self {
        Self {
            isi: Some((stempel, nilai)),
        }
    }

    #[must_use]
    pub fn nilai(&self) -> Option<&T> {
        self.isi.as_ref().map(|(_, v)| v)
    }

    #[must_use]
    pub fn stempel(&self) -> Option<Hlc> {
        self.isi.as_ref().map(|(s, _)| *s)
    }
}

impl<T: Ord + Clone> Lattice for LwwRegister<T> {
    fn join_mut(&mut self, lain: &Self) {
        if let Some(baru) = &lain.isi {
            let ganti = match &self.isi {
                None => true,
                Some(lama) => (baru.0, &baru.1) > (lama.0, &lama.1),
            };
            if ganti {
                self.isi = Some(baru.clone());
            }
        }
    }
}

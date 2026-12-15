use serde::{Deserialize, Serialize};

use super::Lattice;

/// Register monoton: join memilih nilai terbesar, sehingga nilai tidak pernah turun.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct MaxLattice<T> {
    isi: Option<T>,
}

impl<T> Default for MaxLattice<T> {
    fn default() -> Self {
        Self { isi: None }
    }
}

impl<T: Ord + Clone> MaxLattice<T> {
    #[must_use]
    pub fn dari(nilai: T) -> Self {
        Self { isi: Some(nilai) }
    }

    #[must_use]
    pub fn nilai(&self) -> Option<&T> {
        self.isi.as_ref()
    }
}

impl<T: Ord + Clone> Lattice for MaxLattice<T> {
    fn join_mut(&mut self, lain: &Self) {
        if let Some(baru) = &lain.isi
            && self.isi.as_ref().is_none_or(|lama| baru > lama)
        {
            self.isi = Some(baru.clone());
        }
    }
}

//! Tipe data tereplikasi bebas konflik (CRDT) berbasis state.
//!
//! Setiap tipe mengimplementasikan [`Lattice::join`] yang komutatif, asosiatif, dan idempoten.
//! Ketiga sifat itu diuji dengan proptest di `tests/properti.rs` (P1–P3).
//! Mutator mengembalikan delta: nilai bertipe sama yang hanya memuat bagian yang berubah.

mod dot;
mod lww;
mod max;
mod mv;
mod orset;
mod pn;

use std::collections::BTreeMap;

pub use dot::{Dot, KonteksKausal};
pub use lww::LwwRegister;
pub use max::MaxLattice;
pub use mv::MvRegister;
pub use orset::OrSet;
pub use pn::PnCounter;

/// Semilattice join: operasi penggabungan state replika.
pub trait Lattice: Sized {
    /// Menggabungkan `lain` ke dalam `self`.
    fn join_mut(&mut self, lain: &Self);

    /// Versi tanpa mutasi dari [`Lattice::join_mut`].
    #[must_use]
    fn join(&self, lain: &Self) -> Self
    where
        Self: Clone,
    {
        let mut hasil = self.clone();
        hasil.join_mut(lain);
        hasil
    }
}

/// Peta dari kunci ke CRDT: join dilakukan per kunci, kunci yang hanya ada di satu sisi disalin.
impl<K: Ord + Clone, V: Lattice + Clone> Lattice for BTreeMap<K, V> {
    fn join_mut(&mut self, lain: &Self) {
        for (kunci, nilai) in lain {
            match self.get_mut(kunci) {
                Some(milik) => milik.join_mut(nilai),
                None => {
                    self.insert(kunci.clone(), nilai.clone());
                }
            }
        }
    }
}

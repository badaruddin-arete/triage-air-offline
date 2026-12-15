//! Entitas domain tanggap darurat bencana.

mod korban;
mod logistik;
mod triase;

pub use korban::{IdKartu, KodeWilayah, Korban, PenandaRentan, StatusKorban};
pub use logistik::{KunciStok, Permintaan};
pub use triase::{
    BATAS_LAJU_NAPAS, BATAS_PENGISIAN_KAPILER_DS, KategoriTriase, ObservasiStart, klasifikasi_start,
};

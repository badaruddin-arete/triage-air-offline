//! Inti murni `triage-air-offline`.
//!
//! Crate ini tidak melakukan I/O, tidak membaca jam sistem, dan tidak membangkitkan bilangan
//! acak. Waktu fisik dan identitas replika selalu diberikan oleh adapter sebagai argumen,
//! sehingga setiap fungsi dapat diuji ulang dengan masukan yang sama dan hasil yang sama.
//!
//! Susunan modul:
//! - [`clock`]: Hybrid Logical Clock.
//! - [`crdt`]: tipe data tereplikasi (LWW-Register, MV-Register, OR-Set, PN-Counter, lattice maksimum).
//! - [`domain`]: entitas korban, triase START, status evakuasi, kelompok rentan, dan logistik.
//! - [`state`]: komposisi seluruh CRDT dan mutator delta.
//! - [`sync`]: replika, log delta, dan anti-entropi.
//! - [`bundle`]: pengemasan bundle berprioritas, hash, dan pengusiran buffer.
//! - [`laporan`]: agregasi pengkajian cepat dan tabel korban.
//! - [`pertukaran`]: penyiapan dan penerapan paket antarperangkat.

pub mod bundle;
pub mod clock;
pub mod crdt;
pub mod domain;
pub mod laporan;
pub mod pertukaran;
pub mod state;
pub mod sync;

pub use clock::{Hlc, ReplikaId};
pub use crdt::Lattice;

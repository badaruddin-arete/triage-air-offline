//! Replika, log delta, dan anti-entropi berbasis ringkasan delta yang sudah diterima.
//!
//! Setiap mutasi lokal menghasilkan [`Delta`] ber-ID unik `(asal, urut)`. Delta disimpan di
//! log sehingga perangkat perantara (kurir) dapat meneruskan delta milik replika lain.
//! Saat dua perangkat bertemu, masing-masing mengirim [`Ringkasan`] lalu menerima delta yang
//! belum dimilikinya. Urutan kedatangan tidak diasumsikan.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::clock::{Hlc, ReplikaId};
use crate::crdt::Lattice;
use crate::state::{Operasi, TriageState};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct IdDelta {
    pub asal: ReplikaId,
    pub urut: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Delta {
    pub id: IdDelta,
    pub stempel: Hlc,
    pub isi: TriageState,
}

/// Himpunan ID delta yang sudah dimiliki sebuah replika, dikelompokkan per asal.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ringkasan(pub BTreeMap<ReplikaId, BTreeSet<u64>>);

impl Ringkasan {
    #[must_use]
    pub fn memiliki(&self, id: &IdDelta) -> bool {
        self.0.get(&id.asal).is_some_and(|s| s.contains(&id.urut))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Replika {
    pub id: ReplikaId,
    pub jam: Hlc,
    urut_berikut: u64,
    pub state: TriageState,
    log: BTreeMap<IdDelta, Delta>,
}

impl Replika {
    #[must_use]
    pub fn baru(id: ReplikaId) -> Self {
        Self {
            id,
            jam: Hlc::awal(id),
            urut_berikut: 1,
            state: TriageState::default(),
            log: BTreeMap::new(),
        }
    }

    /// Mencatat operasi lokal pada waktu fisik `fisik_ms` dan mengembalikan delta yang dibuat.
    pub fn catat(&mut self, operasi: &Operasi, fisik_ms: u64) -> Delta {
        self.jam = self.jam.tick(fisik_ms);
        let isi = self.state.delta(self.id, self.jam, operasi);
        let delta = Delta {
            id: IdDelta {
                asal: self.id,
                urut: self.urut_berikut,
            },
            stempel: self.jam,
            isi,
        };
        self.urut_berikut = self.urut_berikut.saturating_add(1);
        self.state.join_mut(&delta.isi);
        self.log.insert(delta.id, delta.clone());
        delta
    }

    /// Menerima delta dari luar. Mengembalikan `true` bila delta baru bagi replika ini.
    /// Penerimaan berulang tidak mengubah state (idempoten).
    ///
    /// Delta yang mengaku berasal dari replika ini tetapi tidak ada di log diabaikan. Tanpa
    /// pemeriksaan ini, delta tersebut akan memakai ID yang kelak dipakai [`Replika::catat`],
    /// sehingga delta lokal yang sebenarnya tidak pernah diminta peer dan replika menyimpang.
    pub fn terima(&mut self, delta: &Delta, fisik_ms: u64) -> bool {
        if self.log.contains_key(&delta.id) || self.mengaku_asal_sendiri(delta) {
            return false;
        }
        self.jam = self.jam.terima(delta.stempel, fisik_ms);
        self.state.join_mut(&delta.isi);
        self.log.insert(delta.id, delta.clone());
        true
    }

    /// `true` bila delta memakai ID replika ini tetapi tidak dibuat oleh replika ini.
    #[must_use]
    pub fn mengaku_asal_sendiri(&self, delta: &Delta) -> bool {
        delta.id.asal == self.id && !self.log.contains_key(&delta.id)
    }

    #[must_use]
    pub fn ringkasan(&self) -> Ringkasan {
        let mut r: BTreeMap<ReplikaId, BTreeSet<u64>> = BTreeMap::new();
        for id in self.log.keys() {
            r.entry(id.asal).or_default().insert(id.urut);
        }
        Ringkasan(r)
    }

    /// Delta yang belum dimiliki peer menurut ringkasannya, terurut menurut ID.
    #[must_use]
    pub fn delta_untuk(&self, ringkasan_peer: &Ringkasan) -> Vec<&Delta> {
        self.log
            .values()
            .filter(|d| !ringkasan_peer.memiliki(&d.id))
            .collect()
    }

    pub fn log(&self) -> impl Iterator<Item = &Delta> {
        self.log.values()
    }

    #[must_use]
    pub fn jumlah_delta(&self) -> usize {
        self.log.len()
    }
}

/// Galat baca atau tulis berkas replika.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GalatReplika(pub String);

impl std::fmt::Display for GalatReplika {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "berkas replika tidak valid: {}", self.0)
    }
}

impl std::error::Error for GalatReplika {}

impl Replika {
    /// Serialisasi CBOR deterministik untuk disimpan adapter.
    ///
    /// # Errors
    /// Mengembalikan galat bila serialisasi gagal.
    pub fn ke_bait(&self) -> Result<Vec<u8>, GalatReplika> {
        let mut bait = Vec::new();
        ciborium::into_writer(self, &mut bait).map_err(|e| GalatReplika(e.to_string()))?;
        Ok(bait)
    }

    /// # Errors
    /// Mengembalikan galat bila bait bukan replika yang valid.
    pub fn dari_bait(bait: &[u8]) -> Result<Self, GalatReplika> {
        ciborium::from_reader(bait).map_err(|e| GalatReplika(e.to_string()))
    }
}

/// Serialisasi ringkasan untuk dikirim ke peer.
///
/// # Errors
/// Mengembalikan galat bila serialisasi gagal.
pub fn ringkasan_ke_bait(r: &Ringkasan) -> Result<Vec<u8>, GalatReplika> {
    let mut bait = Vec::new();
    ciborium::into_writer(r, &mut bait).map_err(|e| GalatReplika(e.to_string()))?;
    Ok(bait)
}

/// Ukuran maksimum ringkasan sinkron dari peer.
pub const BATAS_UKURAN_RINGKASAN: usize = 16 * 1024 * 1024;

/// # Errors
/// Mengembalikan galat bila bait melebihi [`BATAS_UKURAN_RINGKASAN`] atau bukan ringkasan
/// yang valid.
pub fn ringkasan_dari_bait(bait: &[u8]) -> Result<Ringkasan, GalatReplika> {
    if bait.len() > BATAS_UKURAN_RINGKASAN {
        return Err(GalatReplika(format!(
            "ringkasan berukuran {} bait melebihi batas {BATAS_UKURAN_RINGKASAN} bait",
            bait.len()
        )));
    }
    ciborium::from_reader(bait).map_err(|e| GalatReplika(e.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{IdKartu, KategoriTriase};

    #[test]
    fn delta_ganda_diabaikan() {
        let mut a = Replika::baru(ReplikaId(1));
        let mut b = Replika::baru(ReplikaId(2));
        let d = a.catat(
            &Operasi::NilaiTriase {
                id: IdKartu("K-1".into()),
                kategori: KategoriTriase::Kuning,
            },
            1_000,
        );
        assert!(b.terima(&d, 2_000));
        assert!(!b.terima(&d, 3_000));
        assert_eq!(a.state, b.state);
        assert!(b.delta_untuk(&a.ringkasan()).is_empty());
        assert_eq!(b.jumlah_delta(), 1);
        assert_eq!(b.log().count(), 1);
    }

    #[test]
    fn simpan_dan_muat_replika() {
        let mut a = Replika::baru(ReplikaId(3));
        a.catat(
            &Operasi::NilaiTriase {
                id: IdKartu("K-9".into()),
                kategori: KategoriTriase::Merah,
            },
            10,
        );
        let muat = Replika::dari_bait(&a.ke_bait().unwrap()).unwrap();
        assert_eq!(muat, a);
        let r = ringkasan_dari_bait(&ringkasan_ke_bait(&a.ringkasan()).unwrap()).unwrap();
        assert_eq!(r, a.ringkasan());
        let galat = Replika::dari_bait(&[0x01]).unwrap_err();
        assert!(galat.to_string().starts_with("berkas replika tidak valid"));
        assert!(ringkasan_dari_bait(&[0xff]).is_err());
        assert!(ringkasan_dari_bait(&vec![0; BATAS_UKURAN_RINGKASAN + 1]).is_err());
    }

    #[test]
    fn delta_palsu_atas_nama_replika_sendiri_tidak_menggeser_log() {
        let op = |kategori| Operasi::NilaiTriase {
            id: IdKartu("K-5".into()),
            kategori,
        };
        let mut a = Replika::baru(ReplikaId(1));
        let mut peniru = Replika::baru(ReplikaId(1));
        let palsu = peniru.catat(&op(KategoriTriase::Hitam), 500);
        assert!(a.mengaku_asal_sendiri(&palsu));
        assert!(!a.terima(&palsu, 1_000));
        let asli = a.catat(&op(KategoriTriase::Merah), 2_000);
        assert_eq!(asli.id, palsu.id);
        let mut b = Replika::baru(ReplikaId(2));
        for d in a
            .delta_untuk(&b.ringkasan())
            .into_iter()
            .cloned()
            .collect::<Vec<_>>()
        {
            b.terima(&d, 3_000);
        }
        assert_eq!(a.state, b.state);
    }
}

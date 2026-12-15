//! Hybrid Logical Clock (HLC) sebagai fungsi murni.
//!
//! Stempel HLC menggabungkan waktu fisik (milidetik) dengan pencacah logis sehingga urutan
//! stempel di satu replika selalu naik, termasuk ketika jam perangkat mundur atau tidak
//! sinkron dengan perangkat lain. Waktu fisik dibaca oleh adapter dan dioper sebagai argumen.

use serde::{Deserialize, Serialize};

/// Identitas replika (perangkat). Dibangkitkan dan dijaga keunikannya oleh adapter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct ReplikaId(pub u32);

/// Stempel HLC. Urutan total: waktu fisik, lalu pencacah logis, lalu ID replika.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Hlc {
    pub waktu_ms: u64,
    pub logis: u32,
    pub replika: ReplikaId,
}

impl Hlc {
    /// Stempel awal sebuah replika sebelum peristiwa pertama.
    #[must_use]
    pub const fn awal(replika: ReplikaId) -> Self {
        Self {
            waktu_ms: 0,
            logis: 0,
            replika,
        }
    }

    /// Stempel untuk peristiwa lokal pada waktu fisik `fisik_ms`.
    ///
    /// Bila jam fisik tidak maju (sama atau mundur), komponen logis dinaikkan sehingga stempel
    /// tetap lebih besar dari stempel sebelumnya.
    #[must_use]
    pub fn tick(self, fisik_ms: u64) -> Self {
        if fisik_ms > self.waktu_ms {
            Self {
                waktu_ms: fisik_ms,
                logis: 0,
                replika: self.replika,
            }
        } else {
            self.naikkan_logis(self.waktu_ms)
        }
    }

    /// Stempel lokal setelah menerima stempel `jauh` dari replika lain.
    #[must_use]
    pub fn terima(self, jauh: Self, fisik_ms: u64) -> Self {
        let maks = self.waktu_ms.max(jauh.waktu_ms).max(fisik_ms);
        if maks == fisik_ms && maks > self.waktu_ms && maks > jauh.waktu_ms {
            return Self {
                waktu_ms: maks,
                logis: 0,
                replika: self.replika,
            };
        }
        let logis_dasar = match (maks == self.waktu_ms, maks == jauh.waktu_ms) {
            (true, true) => self.logis.max(jauh.logis),
            (true, false) => self.logis,
            (false, true) => jauh.logis,
            (false, false) => 0,
        };
        Self {
            waktu_ms: maks,
            logis: logis_dasar,
            replika: self.replika,
        }
        .naikkan_logis(maks)
    }

    fn naikkan_logis(self, waktu_ms: u64) -> Self {
        match self.logis.checked_add(1) {
            Some(logis) => Self {
                waktu_ms,
                logis,
                replika: self.replika,
            },
            None => Self {
                waktu_ms: waktu_ms.saturating_add(1),
                logis: 0,
                replika: self.replika,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const R1: ReplikaId = ReplikaId(1);

    #[test]
    fn jam_maju_mengatur_ulang_logis() {
        let h = Hlc::awal(R1).tick(1_000).tick(2_000);
        assert_eq!((h.waktu_ms, h.logis), (2_000, 0));
    }

    #[test]
    fn jam_mundur_menaikkan_logis() {
        let a = Hlc::awal(R1).tick(5_000);
        let b = a.tick(4_000);
        assert!(b > a);
        assert_eq!((b.waktu_ms, b.logis), (5_000, 1));
    }

    #[test]
    fn terima_stempel_dari_masa_depan() {
        let lokal = Hlc::awal(R1).tick(1_000);
        let jauh = Hlc {
            waktu_ms: 9_000,
            logis: 4,
            replika: ReplikaId(2),
        };
        let hasil = lokal.terima(jauh, 1_500);
        assert_eq!((hasil.waktu_ms, hasil.logis, hasil.replika), (9_000, 5, R1));
    }

    #[test]
    fn terima_dengan_jam_fisik_terdepan() {
        let lokal = Hlc::awal(R1).tick(1_000);
        let jauh = Hlc {
            waktu_ms: 2_000,
            logis: 3,
            replika: ReplikaId(2),
        };
        let hasil = lokal.terima(jauh, 7_000);
        assert_eq!((hasil.waktu_ms, hasil.logis), (7_000, 0));
    }

    #[test]
    fn terima_saat_lokal_terdepan() {
        let lokal = Hlc::awal(R1).tick(8_000).tick(8_000);
        let jauh = Hlc {
            waktu_ms: 2_000,
            logis: 9,
            replika: ReplikaId(2),
        };
        let hasil = lokal.terima(jauh, 100);
        assert_eq!((hasil.waktu_ms, hasil.logis), (8_000, 2));
    }

    #[test]
    fn terima_saat_semua_sama() {
        let lokal = Hlc {
            waktu_ms: 3_000,
            logis: 2,
            replika: R1,
        };
        let jauh = Hlc {
            waktu_ms: 3_000,
            logis: 6,
            replika: ReplikaId(2),
        };
        let hasil = lokal.terima(jauh, 3_000);
        assert_eq!((hasil.waktu_ms, hasil.logis), (3_000, 7));
    }

    #[test]
    fn logis_meluap_memajukan_waktu() {
        let h = Hlc {
            waktu_ms: 10,
            logis: u32::MAX,
            replika: R1,
        };
        let berikut = h.tick(10);
        assert!(berikut > h);
        assert_eq!((berikut.waktu_ms, berikut.logis), (11, 0));
    }
}

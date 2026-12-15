//! Kategori triase START (Simple Triage and Rapid Treatment) dan klasifikasinya.
//!
//! Algoritme mengikuti urutan pemeriksaan START sebagaimana dijelaskan Benson, Koenig, dan
//! Schultz (1996), doi:10.1017/S1049023X0004276X: kemampuan berjalan, pernapasan, laju napas,
//! perfusi, lalu status mental. Fungsi ini membantu pencatatan; keputusan klinis tetap
//! berada pada petugas yang memeriksa.

use std::fmt;

use serde::{Deserialize, Serialize};

/// Empat kelas triase START. Urutan deklarasi adalah urutan prioritas penanganan
/// (MERAH paling didahulukan), sehingga `Ord` dapat dipakai langsung untuk memilih nilai
/// sementara saat terjadi konflik penilaian.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum KategoriTriase {
    /// Immediate: ancaman nyawa yang dapat ditolong dengan tindakan segera.
    #[serde(rename = "MERAH")]
    Merah,
    /// Delayed: cedera serius, penanganan dapat ditunda tanpa ancaman nyawa langsung.
    #[serde(rename = "KUNING")]
    Kuning,
    /// Minor: dapat berjalan sendiri.
    #[serde(rename = "HIJAU")]
    Hijau,
    /// Expectant/Deceased: tidak bernapas setelah jalan napas dibuka.
    #[serde(rename = "HITAM")]
    Hitam,
}

impl KategoriTriase {
    pub const SEMUA: [Self; 4] = [Self::Merah, Self::Kuning, Self::Hijau, Self::Hitam];

    #[must_use]
    pub const fn kode(self) -> &'static str {
        match self {
            Self::Merah => "MERAH",
            Self::Kuning => "KUNING",
            Self::Hijau => "HIJAU",
            Self::Hitam => "HITAM",
        }
    }

    /// Membaca kode kelas; tidak peka huruf besar-kecil.
    #[must_use]
    pub fn dari_kode(kode: &str) -> Option<Self> {
        Self::SEMUA
            .into_iter()
            .find(|k| k.kode().eq_ignore_ascii_case(kode.trim()))
    }
}

impl fmt::Display for KategoriTriase {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.kode())
    }
}

/// Hasil pemeriksaan lapangan yang dibutuhkan algoritme START.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ObservasiStart {
    pub dapat_berjalan: bool,
    pub bernapas_spontan: bool,
    /// Hanya dibaca bila `bernapas_spontan` bernilai salah.
    pub bernapas_setelah_jalan_napas_dibuka: bool,
    pub laju_napas_per_menit: u16,
    pub nadi_radial_teraba: bool,
    /// Waktu pengisian kapiler dalam desidetik (20 = 2 detik).
    pub pengisian_kapiler_ds: u16,
    pub mengikuti_perintah_sederhana: bool,
}

/// Batas laju napas START: di atas 30 kali per menit masuk MERAH.
pub const BATAS_LAJU_NAPAS: u16 = 30;
/// Batas pengisian kapiler START: lebih dari 2 detik masuk MERAH.
pub const BATAS_PENGISIAN_KAPILER_DS: u16 = 20;

/// Klasifikasi deterministik START.
#[must_use]
pub fn klasifikasi_start(o: &ObservasiStart) -> KategoriTriase {
    if o.dapat_berjalan {
        return KategoriTriase::Hijau;
    }
    if !o.bernapas_spontan {
        return if o.bernapas_setelah_jalan_napas_dibuka {
            KategoriTriase::Merah
        } else {
            KategoriTriase::Hitam
        };
    }
    let napas_cepat = o.laju_napas_per_menit > BATAS_LAJU_NAPAS;
    let perfusi_buruk =
        !o.nadi_radial_teraba || o.pengisian_kapiler_ds > BATAS_PENGISIAN_KAPILER_DS;
    if napas_cepat || perfusi_buruk || !o.mengikuti_perintah_sederhana {
        KategoriTriase::Merah
    } else {
        KategoriTriase::Kuning
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stabil() -> ObservasiStart {
        ObservasiStart {
            dapat_berjalan: false,
            bernapas_spontan: true,
            bernapas_setelah_jalan_napas_dibuka: false,
            laju_napas_per_menit: 20,
            nadi_radial_teraba: true,
            pengisian_kapiler_ds: 15,
            mengikuti_perintah_sederhana: true,
        }
    }

    #[test]
    fn korban_yang_berjalan_hijau() {
        let o = ObservasiStart {
            dapat_berjalan: true,
            bernapas_spontan: false,
            ..stabil()
        };
        assert_eq!(klasifikasi_start(&o), KategoriTriase::Hijau);
    }

    #[test]
    fn apnea_setelah_jalan_napas_dibuka_hitam() {
        let o = ObservasiStart {
            bernapas_spontan: false,
            ..stabil()
        };
        assert_eq!(klasifikasi_start(&o), KategoriTriase::Hitam);
    }

    #[test]
    fn bernapas_setelah_reposisi_merah() {
        let o = ObservasiStart {
            bernapas_spontan: false,
            bernapas_setelah_jalan_napas_dibuka: true,
            ..stabil()
        };
        assert_eq!(klasifikasi_start(&o), KategoriTriase::Merah);
    }

    #[test]
    fn batas_laju_napas_dan_kapiler() {
        let tepat_batas = ObservasiStart {
            laju_napas_per_menit: 30,
            pengisian_kapiler_ds: 20,
            ..stabil()
        };
        assert_eq!(klasifikasi_start(&tepat_batas), KategoriTriase::Kuning);
        let napas = ObservasiStart {
            laju_napas_per_menit: 31,
            ..stabil()
        };
        assert_eq!(klasifikasi_start(&napas), KategoriTriase::Merah);
        let kapiler = ObservasiStart {
            pengisian_kapiler_ds: 21,
            ..stabil()
        };
        assert_eq!(klasifikasi_start(&kapiler), KategoriTriase::Merah);
    }

    #[test]
    fn nadi_dan_status_mental() {
        let nadi = ObservasiStart {
            nadi_radial_teraba: false,
            ..stabil()
        };
        assert_eq!(klasifikasi_start(&nadi), KategoriTriase::Merah);
        let mental = ObservasiStart {
            mengikuti_perintah_sederhana: false,
            ..stabil()
        };
        assert_eq!(klasifikasi_start(&mental), KategoriTriase::Merah);
        assert_eq!(klasifikasi_start(&stabil()), KategoriTriase::Kuning);
    }

    #[test]
    fn kode_dua_arah() {
        for k in KategoriTriase::SEMUA {
            assert_eq!(
                KategoriTriase::dari_kode(&k.to_string().to_lowercase()),
                Some(k)
            );
        }
        assert_eq!(KategoriTriase::dari_kode("UNGU"), None);
        assert!(KategoriTriase::Merah < KategoriTriase::Hitam);
    }
}

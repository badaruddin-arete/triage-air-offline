//! Lapisan penerjemah antara nilai JavaScript (JSON, `f64`, bait) dan `triage-core`.
//!
//! Modul ini tidak bergantung pada `wasm-bindgen` sehingga dapat diuji secara native.

use triage_core::ReplikaId;
use triage_core::bundle::KebijakanPrioritas;
use triage_core::domain::{IdKartu, ObservasiStart, klasifikasi_start};
use triage_core::laporan::{daftar_korban, korban_csv, ringkas};
use triage_core::pertukaran::{PaketKeluar, siapkan_paket, terapkan_paket};
use triage_core::state::Operasi;
use triage_core::sync::{Replika, ringkasan_dari_bait, ringkasan_ke_bait};

/// Batas atas bilangan bulat yang aman direpresentasikan `Number` JavaScript (2^53 − 1).
const BATAS_AMAN_JS: f64 = 9_007_199_254_740_991.0;

/// Mengubah stempel waktu JavaScript (milidetik sejak epoch) menjadi `u64`.
///
/// # Errors
/// Menolak nilai tidak hingga, NaN, negatif, pecahan, atau di atas 2^53 − 1.
pub fn waktu_dari_js(ms: f64) -> Result<u64, String> {
    if !(0.0..=BATAS_AMAN_JS).contains(&ms) || ms.fract() != 0.0 {
        return Err(format!(
            "waktu tidak valid: {ms}; gunakan bilangan bulat milidetik 0..=2^53-1"
        ));
    }
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    Ok(ms as u64)
}

/// Mesin satu perangkat: replika lokal dan kebijakan prioritas bundle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mesin {
    replika: Replika,
    kebijakan: KebijakanPrioritas,
}

impl Mesin {
    #[must_use]
    pub fn baru(id_replika: u32) -> Self {
        Self {
            replika: Replika::baru(ReplikaId(id_replika)),
            kebijakan: KebijakanPrioritas::default(),
        }
    }

    /// # Errors
    /// Galat bila bait bukan berkas replika yang valid.
    pub fn muat(bait: &[u8]) -> Result<Self, String> {
        Ok(Self {
            replika: Replika::dari_bait(bait).map_err(|e| e.0)?,
            kebijakan: KebijakanPrioritas::default(),
        })
    }

    /// # Errors
    /// Galat bila serialisasi gagal.
    pub fn simpan(&self) -> Result<Vec<u8>, String> {
        self.replika.ke_bait().map_err(|e| e.0)
    }

    #[must_use]
    pub const fn id_replika(&self) -> u32 {
        self.replika.id.0
    }

    /// Mencatat satu operasi dalam format JSON, misalnya
    /// `{"NilaiTriase":{"id":"CJ-0001","kategori":"MERAH"}}`.
    ///
    /// # Errors
    /// Galat bila JSON tidak sesuai skema operasi atau waktu tidak valid.
    pub fn catat(&mut self, operasi_json: &str, waktu_ms: f64) -> Result<(), String> {
        let operasi: Operasi = serde_json::from_str(operasi_json)
            .map_err(|e| format!("operasi tidak dikenali: {e}"))?;
        self.replika.catat(&operasi, waktu_dari_js(waktu_ms)?);
        Ok(())
    }

    /// Menilai korban dengan algoritme START lalu mencatat kategorinya.
    /// Mengembalikan kode kategori yang dicatat.
    ///
    /// # Errors
    /// Galat bila JSON observasi tidak lengkap, ID kosong, atau waktu tidak valid.
    pub fn nilai_start(
        &mut self,
        id_kartu: &str,
        observasi_json: &str,
        waktu_ms: f64,
    ) -> Result<String, String> {
        if id_kartu.trim().is_empty() {
            return Err("ID kartu triase tidak boleh kosong".to_owned());
        }
        let observasi: ObservasiStart = serde_json::from_str(observasi_json)
            .map_err(|e| format!("observasi START tidak lengkap: {e}"))?;
        let waktu = waktu_dari_js(waktu_ms)?;
        let kategori = klasifikasi_start(&observasi);
        self.replika.catat(
            &Operasi::NilaiTriase {
                id: IdKartu(id_kartu.to_owned()),
                kategori,
            },
            waktu,
        );
        Ok(kategori.kode().to_owned())
    }

    /// # Errors
    /// Galat bila serialisasi gagal.
    pub fn ringkasan_sinkron(&self) -> Result<Vec<u8>, String> {
        ringkasan_ke_bait(&self.replika.ringkasan()).map_err(|e| e.0)
    }

    /// # Errors
    /// Galat bila ringkasan peer rusak, kapasitas nol, atau waktu tidak valid.
    pub fn siapkan_paket(
        &self,
        ringkasan_peer: &[u8],
        kapasitas: u32,
        waktu_ms: f64,
    ) -> Result<PaketKeluar, String> {
        if kapasitas == 0 {
            return Err("kapasitas paket minimal 1 bundle".to_owned());
        }
        let ringkasan = ringkasan_dari_bait(ringkasan_peer).map_err(|e| e.0)?;
        let kapasitas = usize::try_from(kapasitas).map_err(|e| e.to_string())?;
        siapkan_paket(
            &self.replika,
            &ringkasan,
            kapasitas,
            waktu_dari_js(waktu_ms)?,
            &self.kebijakan,
        )
        .map_err(|e| e.to_string())
    }

    /// Menerapkan paket dan mengembalikan hasilnya sebagai JSON.
    ///
    /// # Errors
    /// Galat bila kerangka paket rusak atau waktu tidak valid.
    pub fn terapkan_paket(&mut self, bait: &[u8], waktu_ms: f64) -> Result<String, String> {
        let hasil = terapkan_paket(&mut self.replika, bait, waktu_dari_js(waktu_ms)?)
            .map_err(|e| e.to_string())?;
        serde_json::to_string(&hasil).map_err(|e| e.to_string())
    }

    /// # Errors
    /// Galat bila serialisasi gagal.
    pub fn laporan_json(&self) -> Result<String, String> {
        serde_json::to_string(&ringkas(&self.replika.state)).map_err(|e| e.to_string())
    }

    /// # Errors
    /// Galat bila serialisasi gagal.
    pub fn korban_json(&self) -> Result<String, String> {
        serde_json::to_string(&daftar_korban(&self.replika.state)).map_err(|e| e.to_string())
    }

    #[must_use]
    pub fn korban_csv(&self) -> String {
        korban_csv(&self.replika.state)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const OBSERVASI_MERAH: &str = r#"{"dapat_berjalan":false,"bernapas_spontan":true,
        "bernapas_setelah_jalan_napas_dibuka":false,"laju_napas_per_menit":34,
        "nadi_radial_teraba":true,"pengisian_kapiler_ds":15,"mengikuti_perintah_sederhana":true}"#;

    #[test]
    fn waktu_js_divalidasi() {
        assert_eq!(waktu_dari_js(1_765_771_200_000.0), Ok(1_765_771_200_000));
        assert_eq!(waktu_dari_js(0.0), Ok(0));
        for buruk in [f64::NAN, f64::INFINITY, -1.0, 1.5, 9_007_199_254_740_992.0] {
            assert!(waktu_dari_js(buruk).is_err(), "{buruk} harus ditolak");
        }
    }

    #[test]
    fn start_dicatat_dan_tampil_di_laporan() {
        let mut m = Mesin::baru(4);
        assert_eq!(m.id_replika(), 4);
        let k = m
            .nilai_start("PL-0001", OBSERVASI_MERAH, 1_000.0)
            .expect("START");
        assert_eq!(k, "MERAH");
        let laporan: serde_json::Value =
            serde_json::from_str(&m.laporan_json().expect("laporan")).expect("json");
        assert_eq!(laporan["per_kategori"]["MERAH"], 1);
        let korban: serde_json::Value =
            serde_json::from_str(&m.korban_json().expect("korban")).expect("json");
        assert_eq!(korban[0]["id_kartu"], "PL-0001");
        assert!(m.korban_csv().contains("PL-0001,MERAH"));
    }

    #[test]
    fn masukan_buruk_ditolak_tanpa_mengubah_state() {
        let mut m = Mesin::baru(1);
        let awal = m.clone();
        assert!(m.catat(r#"{"Hapus":{}}"#, 1.0).is_err());
        assert!(
            m.catat(r#"{"NilaiTriase":{"id":"A","kategori":"UNGU"}}"#, 1.0)
                .is_err()
        );
        assert!(m.nilai_start(" ", OBSERVASI_MERAH, 1.0).is_err());
        assert!(
            m.nilai_start("A", r#"{"dapat_berjalan":true}"#, 1.0)
                .is_err()
        );
        assert!(
            m.catat(r#"{"NilaiTriase":{"id":"A","kategori":"HIJAU"}}"#, f64::NAN)
                .is_err()
        );
        assert!(m.terapkan_paket(&[0xff, 0x00], 1.0).is_err());
        assert!(Mesin::muat(&[1, 2, 3]).is_err());
        assert_eq!(m, awal);
    }

    #[test]
    fn dua_perangkat_bertukar_paket_melalui_bait() {
        let mut posko = Mesin::baru(1);
        let mut pusat = Mesin::baru(2);
        posko
            .catat(
                r#"{"StokKeluar":{"kunci":{"posko":"POSKO-A","barang":"AIR_BERSIH_L"},"jumlah":20}}"#,
                10.0,
            )
            .expect("catat");
        posko
            .nilai_start("PL-0002", OBSERVASI_MERAH, 11.0)
            .expect("START");
        let ringkasan = pusat.ringkasan_sinkron().expect("ringkasan");
        assert!(posko.siapkan_paket(&ringkasan, 0, 12.0).is_err());
        let paket = posko.siapkan_paket(&ringkasan, 8, 12.0).expect("paket");
        assert_eq!(paket.rincian.per_prioritas, [1, 1, 0]);
        let hasil = pusat.terapkan_paket(&paket.bait, 13.0).expect("impor");
        assert_eq!(hasil, r#"{"diterima":2,"duplikat":0,"ditolak":[]}"#);

        let dipulihkan = Mesin::muat(&pusat.simpan().expect("simpan")).expect("muat");
        assert_eq!(dipulihkan, pusat);
        assert_eq!(dipulihkan.korban_csv(), posko.korban_csv());
    }
}

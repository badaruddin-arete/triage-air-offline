//! Jembatan WebAssembly untuk antarmuka peramban `triage-air-offline`.
//!
//! Seluruh logika ada di [`inti`]; berkas ini hanya memetakan galat ke `JsError`.

pub mod inti;

use wasm_bindgen::prelude::*;

use inti::Mesin;

fn galat(pesan: String) -> JsError {
    JsError::new(&pesan)
}

/// Replika lokal yang dipakai antarmuka peramban.
#[wasm_bindgen]
pub struct MesinTriase {
    mesin: Mesin,
}

/// Paket keluaran: bait paket dan rincian jumlah bundle per prioritas.
#[wasm_bindgen]
pub struct PaketTriase {
    bait: Vec<u8>,
    rincian: String,
}

#[wasm_bindgen]
impl PaketTriase {
    #[must_use]
    pub fn bait(&self) -> Vec<u8> {
        self.bait.clone()
    }

    /// JSON `{"per_prioritas":[p0,p1,p2],"ditinggal":n}`.
    #[must_use]
    pub fn rincian(&self) -> String {
        self.rincian.clone()
    }
}

#[wasm_bindgen]
impl MesinTriase {
    #[wasm_bindgen(constructor)]
    #[must_use]
    pub fn new(id_replika: u32) -> Self {
        Self {
            mesin: Mesin::baru(id_replika),
        }
    }

    /// # Errors
    /// Galat bila bait bukan berkas replika yang valid.
    pub fn muat(bait: &[u8]) -> Result<Self, JsError> {
        Mesin::muat(bait).map(|mesin| Self { mesin }).map_err(galat)
    }

    /// # Errors
    /// Galat bila serialisasi gagal.
    pub fn simpan(&self) -> Result<Vec<u8>, JsError> {
        self.mesin.simpan().map_err(galat)
    }

    #[wasm_bindgen(getter, js_name = idReplika)]
    #[must_use]
    pub fn id_replika(&self) -> u32 {
        self.mesin.id_replika()
    }

    /// # Errors
    /// Galat bila operasi atau waktu tidak valid.
    pub fn catat(&mut self, operasi_json: &str, waktu_ms: f64) -> Result<(), JsError> {
        self.mesin.catat(operasi_json, waktu_ms).map_err(galat)
    }

    /// # Errors
    /// Galat bila observasi, ID, atau waktu tidak valid.
    #[wasm_bindgen(js_name = nilaiStart)]
    pub fn nilai_start(
        &mut self,
        id_kartu: &str,
        observasi_json: &str,
        waktu_ms: f64,
    ) -> Result<String, JsError> {
        self.mesin
            .nilai_start(id_kartu, observasi_json, waktu_ms)
            .map_err(galat)
    }

    /// # Errors
    /// Galat bila serialisasi gagal.
    #[wasm_bindgen(js_name = ringkasanSinkron)]
    pub fn ringkasan_sinkron(&self) -> Result<Vec<u8>, JsError> {
        self.mesin.ringkasan_sinkron().map_err(galat)
    }

    /// # Errors
    /// Galat bila ringkasan peer rusak, kapasitas nol, atau waktu tidak valid.
    #[wasm_bindgen(js_name = siapkanPaket)]
    pub fn siapkan_paket(
        &self,
        ringkasan_peer: &[u8],
        kapasitas: u32,
        waktu_ms: f64,
    ) -> Result<PaketTriase, JsError> {
        let paket = self
            .mesin
            .siapkan_paket(ringkasan_peer, kapasitas, waktu_ms)
            .map_err(galat)?;
        let rincian = serde_json::to_string(&paket.rincian).map_err(|e| galat(e.to_string()))?;
        Ok(PaketTriase {
            bait: paket.bait,
            rincian,
        })
    }

    /// # Errors
    /// Galat bila kerangka paket rusak atau waktu tidak valid.
    #[wasm_bindgen(js_name = terapkanPaket)]
    pub fn terapkan_paket(&mut self, bait: &[u8], waktu_ms: f64) -> Result<String, JsError> {
        self.mesin.terapkan_paket(bait, waktu_ms).map_err(galat)
    }

    /// # Errors
    /// Galat bila serialisasi gagal.
    #[wasm_bindgen(js_name = laporanJson)]
    pub fn laporan_json(&self) -> Result<String, JsError> {
        self.mesin.laporan_json().map_err(galat)
    }

    /// # Errors
    /// Galat bila serialisasi gagal.
    #[wasm_bindgen(js_name = korbanJson)]
    pub fn korban_json(&self) -> Result<String, JsError> {
        self.mesin.korban_json().map_err(galat)
    }

    #[wasm_bindgen(js_name = korbanCsv)]
    #[must_use]
    pub fn korban_csv(&self) -> String {
        self.mesin.korban_csv()
    }
}

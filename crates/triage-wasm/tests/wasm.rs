//! Uji jembatan pada target `wasm32-unknown-unknown` (dijalankan dengan Node.js).
#![cfg(target_arch = "wasm32")]
#![allow(clippy::unwrap_used, clippy::expect_used)]

use triage_wasm::MesinTriase;
use wasm_bindgen_test::wasm_bindgen_test;

#[wasm_bindgen_test]
fn pertukaran_paket_antara_dua_mesin() {
    let mut posko = MesinTriase::new(31);
    posko
        .catat(
            r#"{"NilaiTriase":{"id":"SL-0001","kategori":"KUNING"}}"#,
            1_765_771_200_000.0,
        )
        .unwrap();
    let mut pusat = MesinTriase::new(32);
    let paket = posko
        .siapkan_paket(&pusat.ringkasan_sinkron().unwrap(), 4, 1_765_771_260_000.0)
        .unwrap();
    assert_eq!(
        paket.rincian(),
        r#"{"per_prioritas":[1,0,0],"ditinggal":0}"#
    );
    let hasil = pusat
        .terapkan_paket(&paket.bait(), 1_765_771_320_000.0)
        .unwrap();
    assert_eq!(hasil, r#"{"diterima":1,"duplikat":0,"ditolak":[]}"#);
    assert_eq!(pusat.korban_csv(), posko.korban_csv());
    assert_eq!(pusat.id_replika(), 32);
}

#[wasm_bindgen_test]
fn waktu_nan_ditolak() {
    let mut m = MesinTriase::new(1);
    assert!(
        m.catat(r#"{"NilaiTriase":{"id":"A","kategori":"HIJAU"}}"#, f64::NAN)
            .is_err()
    );
}

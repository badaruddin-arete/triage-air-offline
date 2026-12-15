//! Uji ujung ke ujung biner `triage` pada dua laptop posko yang bertukar paket lewat kurir.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

struct Folder(PathBuf);

impl Folder {
    fn baru(nama: &str) -> Self {
        let p = std::env::temp_dir().join(format!("triage-cli-{nama}-{}", std::process::id()));
        if p.exists() {
            std::fs::remove_dir_all(&p).unwrap();
        }
        std::fs::create_dir_all(&p).unwrap();
        Self(p)
    }
    fn berkas(&self, nama: &str) -> PathBuf {
        self.0.join(nama)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn triage(berkas: &Path, argumen: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_triage"))
        .arg("--berkas")
        .arg(berkas)
        .args(argumen)
        .output()
        .unwrap()
}

fn sukses(berkas: &Path, argumen: &[&str]) -> String {
    let o = triage(berkas, argumen);
    assert!(
        o.status.success(),
        "{argumen:?} gagal: {}",
        String::from_utf8_lossy(&o.stderr)
    );
    String::from_utf8(o.stdout).unwrap()
}

#[test]
fn dua_posko_bertukar_paket_dan_laporan_sama() {
    let f = Folder::baru("alur");
    let a = f.berkas("posko-a.tao");
    let b = f.berkas("posko-b.tao");
    sukses(&a, &["init", "--replika", "41"]);
    sukses(&b, &["init", "--replika", "42"]);

    let keluaran = sukses(
        &a,
        &[
            "triase",
            "BG-0001",
            "--start",
            "--laju-napas",
            "36",
            "--kapiler-ds",
            "18",
        ],
    );
    assert!(keluaran.contains("BG-0001 dicatat sebagai MERAH"));
    sukses(&a, &["penanda", "BG-0001", "LANJUT_USIA"]);
    sukses(&a, &["lokasi", "BG-0001", "63.03.05.2001"]);
    sukses(&a, &["stok", "POSKO-ALUH", "BERAS_KG", "--masuk", "100"]);
    sukses(&b, &["triase", "BG-0001", "--kategori", "KUNING"]);
    sukses(&b, &["status", "BG-0001", "DIEVAKUASI"]);
    sukses(&b, &["permintaan", "POSKO-ALUH", "OBAT_ORALIT", "50"]);

    let ringkasan_b = f.berkas("b.ringkasan");
    sukses(
        &b,
        &[
            "ringkasan-sinkron",
            "--keluar",
            ringkasan_b.to_str().unwrap(),
        ],
    );
    let paket_ab = f.berkas("a-ke-b.paket");
    let pesan = sukses(
        &a,
        &[
            "ekspor",
            "--ringkasan-peer",
            ringkasan_b.to_str().unwrap(),
            "--kapasitas",
            "10",
            "--keluar",
            paket_ab.to_str().unwrap(),
        ],
    );
    assert!(pesan.contains("P0 3, P1 0, P2 1"), "{pesan}");
    let impor = sukses(&b, &["impor", paket_ab.to_str().unwrap()]);
    assert!(
        impor.contains("4 baru, 0 sudah dimiliki, 0 ditolak"),
        "{impor}"
    );
    let ulang = sukses(&b, &["impor", paket_ab.to_str().unwrap()]);
    assert!(ulang.contains("0 baru, 4 sudah dimiliki"), "{ulang}");

    let ringkasan_a = f.berkas("a.ringkasan");
    sukses(
        &a,
        &[
            "ringkasan-sinkron",
            "--keluar",
            ringkasan_a.to_str().unwrap(),
        ],
    );
    let paket_ba = f.berkas("b-ke-a.paket");
    sukses(
        &b,
        &[
            "ekspor",
            "--ringkasan-peer",
            ringkasan_a.to_str().unwrap(),
            "--keluar",
            paket_ba.to_str().unwrap(),
        ],
    );
    sukses(&a, &["impor", paket_ba.to_str().unwrap()]);

    let csv_a = sukses(&a, &["laporan", "--format", "csv"]);
    let csv_b = sukses(&b, &["laporan", "--format", "csv"]);
    assert_eq!(csv_a, csv_b);
    assert!(csv_a.contains("BG-0001,MERAH,MERAH|KUNING,YA,DIEVAKUASI,63.03.05.2001,LANJUT_USIA"));
    let laporan: serde_json::Value =
        serde_json::from_str(&sukses(&a, &["laporan", "--format", "json"])).unwrap();
    assert_eq!(laporan["konflik_triase"], 1);
    assert_eq!(laporan["permintaan_terbuka"], 1);
}

#[test]
fn defisit_dilaporkan_sebagai_peringatan() {
    let f = Folder::baru("defisit");
    let a = f.berkas("gudang.tao");
    sukses(&a, &["init", "--replika", "7"]);
    sukses(
        &a,
        &["stok", "POSKO-PALU", "TERPAL_LEMBAR", "--masuk", "10"],
    );
    let pesan = sukses(
        &a,
        &["stok", "POSKO-PALU", "TERPAL_LEMBAR", "--keluar", "12"],
    );
    assert!(pesan.contains("Stok TERPAL_LEMBAR di POSKO-PALU: -2."));
    assert!(pesan.contains("defisit"));
}

#[test]
fn galat_ditampilkan_dalam_bahasa_indonesia() {
    let f = Folder::baru("galat");
    let a = f.berkas("posko.tao");
    sukses(&a, &["init", "--replika", "1"]);
    let o = triage(&a, &["init", "--replika", "2"]);
    assert!(!o.status.success());
    assert!(String::from_utf8_lossy(&o.stderr).contains("sudah ada"));

    let rusak = f.berkas("rusak.paket");
    std::fs::write(&rusak, b"bukan paket").unwrap();
    let o = triage(&a, &["impor", rusak.to_str().unwrap()]);
    assert!(!o.status.success());
    assert!(String::from_utf8_lossy(&o.stderr).starts_with("galat: data tidak valid"));

    let o = triage(&f.berkas("tidak-ada.tao"), &["laporan"]);
    assert!(String::from_utf8_lossy(&o.stderr).contains("gagal mengakses"));

    let o = triage(&a, &["triase", "X-1", "--kategori", "UNGU"]);
    assert!(!o.status.success());
}

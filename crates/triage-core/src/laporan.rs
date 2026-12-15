//! Agregasi pengkajian cepat (Pasal 49 UU 24/2007): jumlah korban per kategori, per status,
//! per wilayah, kelompok rentan, defisit stok, dan permintaan terbuka.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use serde::{Deserialize, Serialize};

use crate::domain::KategoriTriase;
use crate::state::{Defisit, TriageState};

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RingkasanPengkajian {
    pub total_korban: u64,
    /// Menurut kategori sementara; kunci `BELUM_DINILAI` untuk korban tanpa penilaian.
    pub per_kategori: BTreeMap<String, u64>,
    pub konflik_triase: u64,
    pub per_status: BTreeMap<String, u64>,
    pub per_wilayah: BTreeMap<String, u64>,
    pub kelompok_rentan: BTreeMap<String, u64>,
    pub defisit: Vec<Defisit>,
    pub permintaan_terbuka: u64,
}

const BELUM: &str = "BELUM_DINILAI";
const TANPA_WILAYAH: &str = "TANPA_WILAYAH";

fn tambah(peta: &mut BTreeMap<String, u64>, kunci: &str) {
    *peta.entry(kunci.to_owned()).or_insert(0) += 1;
}

#[must_use]
pub fn ringkas(state: &TriageState) -> RingkasanPengkajian {
    let mut r = RingkasanPengkajian::default();
    for korban in state.korban.values() {
        r.total_korban += 1;
        tambah(
            &mut r.per_kategori,
            korban.kategori_sementara().map_or(BELUM, |k| k.kode()),
        );
        if korban.konflik_triase() {
            r.konflik_triase += 1;
        }
        if let Some(s) = korban.status.nilai() {
            tambah(&mut r.per_status, s.kode());
        }
        tambah(
            &mut r.per_wilayah,
            korban
                .lokasi
                .nilai()
                .map_or(TANPA_WILAYAH, |w| w.0.as_str()),
        );
        for p in korban.penanda.elemen() {
            tambah(&mut r.kelompok_rentan, p.kode());
        }
    }
    r.defisit = state.defisit();
    r.permintaan_terbuka = state.permintaan.jumlah() as u64;
    r
}

/// Tampilan satu korban untuk antarmuka.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BarisKorban {
    pub id_kartu: String,
    pub kategori_sementara: Option<String>,
    pub penilaian: Vec<String>,
    pub konflik: bool,
    pub status: Option<String>,
    pub kode_wilayah: Option<String>,
    pub nama: Option<String>,
    pub catatan: Option<String>,
    pub kelompok_rentan: Vec<String>,
}

/// Daftar korban terurut menurut prioritas penanganan, lalu menurut ID kartu.
#[must_use]
pub fn daftar_korban(state: &TriageState) -> Vec<BarisKorban> {
    let mut baris: Vec<(Option<KategoriTriase>, BarisKorban)> = state
        .korban
        .iter()
        .map(|(id, k)| {
            let kategori = k.kategori_sementara();
            (
                kategori,
                BarisKorban {
                    id_kartu: id.0.clone(),
                    kategori_sementara: kategori.map(|c| c.kode().to_owned()),
                    penilaian: k.penilaian().iter().map(|p| p.kode().to_owned()).collect(),
                    konflik: k.konflik_triase(),
                    status: k.status.nilai().map(|s| s.kode().to_owned()),
                    kode_wilayah: k.lokasi.nilai().map(|w| w.0.clone()),
                    nama: k.nama.nilai().cloned(),
                    catatan: k.catatan.nilai().cloned(),
                    kelompok_rentan: k.penanda.elemen().map(|p| p.kode().to_owned()).collect(),
                },
            )
        })
        .collect();
    baris.sort_by(|a, b| {
        (a.0.is_none(), a.0, &a.1.id_kartu).cmp(&(b.0.is_none(), b.0, &b.1.id_kartu))
    });
    baris.into_iter().map(|(_, b)| b).collect()
}

/// Sel CSV menurut RFC 4180. Sel yang diawali `=`, `+`, `-`, `@`, tab, atau CR diberi awalan
/// apostrof agar tidak dijalankan sebagai rumus saat dibuka di aplikasi lembar kerja; nilai
/// sel berasal dari perangkat lain dan tidak tepercaya.
fn sel_csv(nilai: &str) -> String {
    let aman = if nilai.starts_with(['=', '+', '-', '@', '\t', '\r']) {
        format!("'{nilai}")
    } else {
        nilai.to_owned()
    };
    let butuh_kutip = aman.contains([',', '"', '\n', '\r']);
    let bersih = aman.replace('"', "\"\"");
    if butuh_kutip {
        format!("\"{bersih}\"")
    } else {
        bersih
    }
}

/// Tabel korban dalam format CSV (RFC 4180) dengan baris kepala.
#[must_use]
pub fn korban_csv(state: &TriageState) -> String {
    let mut keluaran = String::from(
        "id_kartu,kategori_sementara,penilaian,konflik,status,kode_wilayah,kelompok_rentan\r\n",
    );
    for (id, k) in &state.korban {
        let penilaian = k
            .penilaian()
            .iter()
            .map(|p| p.kode())
            .collect::<Vec<_>>()
            .join("|");
        let rentan = k
            .penanda
            .elemen()
            .map(|p| p.kode())
            .collect::<Vec<_>>()
            .join("|");
        let baris = [
            sel_csv(&id.0),
            k.kategori_sementara()
                .map_or(BELUM, |c| c.kode())
                .to_owned(),
            penilaian,
            if k.konflik_triase() { "YA" } else { "TIDAK" }.to_owned(),
            k.status.nilai().map_or("", |s| s.kode()).to_owned(),
            sel_csv(k.lokasi.nilai().map_or("", |w| w.0.as_str())),
            rentan,
        ];
        let _ = write!(keluaran, "{}\r\n", baris.join(","));
    }
    keluaran
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn daftar_korban_mendahulukan_merah_dan_menaruh_belum_dinilai_di_akhir() {
        use crate::ReplikaId;
        use crate::domain::{IdKartu, StatusKorban};
        use crate::state::Operasi;
        use crate::sync::Replika;
        let mut r = Replika::baru(ReplikaId(1));
        let ops = [
            Operasi::UbahStatus {
                id: IdKartu("A-01".into()),
                status: StatusKorban::Ditemukan,
            },
            Operasi::NilaiTriase {
                id: IdKartu("A-02".into()),
                kategori: KategoriTriase::Hijau,
            },
            Operasi::NilaiTriase {
                id: IdKartu("A-03".into()),
                kategori: KategoriTriase::Merah,
            },
            Operasi::AturNama {
                id: IdKartu("A-03".into()),
                nama: "Sari".into(),
            },
        ];
        for (i, op) in ops.iter().enumerate() {
            r.catat(op, i as u64 + 1);
        }
        let d = daftar_korban(&r.state);
        let urutan: Vec<&str> = d.iter().map(|b| b.id_kartu.as_str()).collect();
        assert_eq!(urutan, ["A-03", "A-02", "A-01"]);
        assert_eq!(d[0].nama.as_deref(), Some("Sari"));
        assert_eq!(d[2].kategori_sementara, None);
        assert_eq!(d[2].status.as_deref(), Some("DITEMUKAN"));
    }

    #[test]
    fn sel_csv_dikutip_bila_perlu() {
        assert_eq!(sel_csv("biasa"), "biasa");
        assert_eq!(sel_csv("a,b"), "\"a,b\"");
        assert_eq!(sel_csv("kata \"x\""), "\"kata \"\"x\"\"\"");
        assert_eq!(sel_csv("=HYPERLINK(1)"), "'=HYPERLINK(1)");
        assert_eq!(sel_csv("@SUM(A1)"), "'@SUM(A1)");
        assert_eq!(sel_csv("-5,x"), "\"'-5,x\"");
    }
}

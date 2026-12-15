//! Pertukaran paket antarperangkat: menyiapkan paket untuk peer atau kurir dan menerapkan
//! paket yang diterima. Modul ini dipakai bersama oleh jembatan WASM dan CLI.

use serde::{Deserialize, Serialize};

use crate::bundle::{
    Bundle, GalatBundle, KebijakanPrioritas, Prioritas, decode_paket, encode_paket, evict,
};
use crate::sync::{Replika, Ringkasan};

/// Paket siap kirim beserta rinciannya.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PaketKeluar {
    pub bait: Vec<u8>,
    pub rincian: RincianPaket,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RincianPaket {
    /// Jumlah bundle di dalam paket untuk P0, P1, P2.
    pub per_prioritas: [u64; 3],
    /// Delta yang dibutuhkan peer tetapi tidak muat atau sudah kedaluwarsa.
    pub ditinggal: u64,
}

/// Hasil menerapkan paket pada replika.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct HasilImpor {
    pub diterima: u64,
    pub duplikat: u64,
    /// Pesan galat untuk setiap bundle yang ditolak.
    pub ditolak: Vec<String>,
}

const fn indeks(p: Prioritas) -> usize {
    match p {
        Prioritas::P0 => 0,
        Prioritas::P1 => 1,
        Prioritas::P2 => 2,
    }
}

/// Menyiapkan paket berisi delta yang belum dimiliki peer, dibatasi `kapasitas` bundle.
///
/// # Errors
/// Mengembalikan galat bila serialisasi bundle gagal.
pub fn siapkan_paket(
    replika: &Replika,
    ringkasan_peer: &Ringkasan,
    kapasitas: usize,
    sekarang_ms: u64,
    kebijakan: &KebijakanPrioritas,
) -> Result<PaketKeluar, GalatBundle> {
    let buffer: Vec<Bundle> = replika
        .delta_untuk(ringkasan_peer)
        .into_iter()
        .map(|d| Bundle::baru(d.clone(), &replika.state, kebijakan))
        .collect();
    let hasil = evict(buffer, kapasitas, sekarang_ms);
    let mut rincian = RincianPaket {
        ditinggal: hasil.buang.len() as u64,
        ..RincianPaket::default()
    };
    for b in &hasil.simpan {
        rincian.per_prioritas[indeks(b.prioritas)] += 1;
    }
    Ok(PaketKeluar {
        bait: encode_paket(&hasil.simpan)?,
        rincian,
    })
}

/// Menerapkan paket. Bundle rusak ditolak satu per satu; bundle valid tetap diterapkan.
///
/// # Errors
/// Mengembalikan galat bila kerangka paket tidak dapat dibaca sama sekali.
pub fn terapkan_paket(
    replika: &mut Replika,
    bait: &[u8],
    sekarang_ms: u64,
) -> Result<HasilImpor, GalatBundle> {
    let isi = decode_paket(bait)?;
    let mut hasil = HasilImpor {
        ditolak: isi.ditolak.iter().map(ToString::to_string).collect(),
        ..HasilImpor::default()
    };
    for b in &isi.bundle {
        if replika.mengaku_asal_sendiri(&b.delta) {
            hasil.ditolak.push(format!(
                "delta {}/{} memakai nomor replika perangkat ini; diabaikan",
                b.delta.id.asal.0, b.delta.id.urut
            ));
        } else if replika.terima(&b.delta, sekarang_ms) {
            hasil.diterima += 1;
        } else {
            hasil.duplikat += 1;
        }
    }
    Ok(hasil)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ReplikaId;
    use crate::domain::{IdKartu, KategoriTriase, KunciStok};
    use crate::state::Operasi;

    fn posko_dengan_tiga_delta() -> Replika {
        let mut r = Replika::baru(ReplikaId(1));
        r.catat(
            &Operasi::NilaiTriase {
                id: IdKartu("LB-0001".into()),
                kategori: KategoriTriase::Merah,
            },
            10,
        );
        r.catat(
            &Operasi::NilaiTriase {
                id: IdKartu("LB-0002".into()),
                kategori: KategoriTriase::Hijau,
            },
            20,
        );
        r.catat(
            &Operasi::StokMasuk {
                kunci: KunciStok {
                    posko: "POSKO-LEBAK".into(),
                    barang: "SELIMUT_LEMBAR".into(),
                },
                jumlah: 5,
            },
            30,
        );
        r
    }

    #[test]
    fn paket_dibatasi_kapasitas_dan_diterapkan_sekali() {
        let posko = posko_dengan_tiga_delta();
        let mut pusat = Replika::baru(ReplikaId(2));
        let k = KebijakanPrioritas::default();
        let paket = siapkan_paket(&posko, &pusat.ringkasan(), 2, 40, &k).expect("paket");
        assert_eq!(paket.rincian.per_prioritas, [2, 0, 0]);
        assert_eq!(paket.rincian.ditinggal, 1);

        let h = terapkan_paket(&mut pusat, &paket.bait, 50).expect("impor");
        assert_eq!((h.diterima, h.duplikat), (2, 0));
        assert!(h.ditolak.is_empty());
        let ulang = terapkan_paket(&mut pusat, &paket.bait, 60).expect("impor ulang");
        assert_eq!((ulang.diterima, ulang.duplikat), (0, 2));

        let sisa = siapkan_paket(&posko, &pusat.ringkasan(), 10, 70, &k).expect("paket sisa");
        assert_eq!(sisa.rincian.per_prioritas, [0, 0, 1]);
        terapkan_paket(&mut pusat, &sisa.bait, 80).expect("impor sisa");
        assert_eq!(pusat.state, posko.state);
    }

    #[test]
    fn delta_atas_nama_penerima_ditolak_dengan_alasan() {
        let posko = posko_dengan_tiga_delta();
        let mut kembaran = Replika::baru(posko.id);
        let k = KebijakanPrioritas::default();
        let paket = siapkan_paket(&posko, &kembaran.ringkasan(), 10, 40, &k).expect("paket");
        let h = terapkan_paket(&mut kembaran, &paket.bait, 50).expect("impor");
        assert_eq!(h.diterima, 0);
        assert_eq!(h.ditolak.len(), 3);
        assert!(
            h.ditolak
                .iter()
                .all(|p| p.contains("nomor replika perangkat ini"))
        );
        assert_eq!(kembaran.jumlah_delta(), 0);
    }

    #[test]
    fn paket_tanpa_kerangka_larik_ditolak() {
        let mut r = Replika::baru(ReplikaId(3));
        assert!(terapkan_paket(&mut r, &[0x01], 1).is_err());
        assert_eq!(r.jumlah_delta(), 0);
    }
}

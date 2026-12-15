//! Skenario uji tanggap darurat dengan data fiktif berlatar Indonesia.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::BTreeMap;

use serde::Deserialize;
use triage_core::bundle::{
    Bundle, GalatBundle, KebijakanPrioritas, Prioritas, decode_paket, encode_paket, evict,
};
use triage_core::domain::{IdKartu, KategoriTriase, KunciStok, PenandaRentan, StatusKorban};
use triage_core::laporan::{korban_csv, ringkas};
use triage_core::state::Operasi;
use triage_core::sync::{Delta, Replika};
use triage_core::{Lattice, ReplikaId};

#[derive(Debug, Deserialize)]
struct Langkah {
    replika: u32,
    waktu_ms: u64,
    operasi: Operasi,
}

fn muat(json: &str) -> Vec<Langkah> {
    serde_json::from_str(json).expect("fixture harus valid")
}

/// Menjalankan fixture; setiap replika hanya mencatat operasinya sendiri (tanpa sinkronisasi).
fn jalankan(langkah: &[Langkah]) -> BTreeMap<u32, Replika> {
    let mut replika: BTreeMap<u32, Replika> = BTreeMap::new();
    for l in langkah {
        replika
            .entry(l.replika)
            .or_insert_with(|| Replika::baru(ReplikaId(l.replika)))
            .catat(&l.operasi, l.waktu_ms);
    }
    replika
}

fn sinkron_penuh(a: &mut Replika, b: &mut Replika, waktu_ms: u64) {
    let ke_b: Vec<Delta> = a.delta_untuk(&b.ringkasan()).into_iter().cloned().collect();
    let ke_a: Vec<Delta> = b.delta_untuk(&a.ringkasan()).into_iter().cloned().collect();
    for d in &ke_b {
        b.terima(d, waktu_ms);
    }
    for d in &ke_a {
        a.terima(d, waktu_ms);
    }
}

fn id(s: &str) -> IdKartu {
    IdKartu(s.to_owned())
}

#[test]
fn gempa_darat_konflik_triase_terlihat_dan_merah_sementara() {
    let mut r = jalankan(&muat(include_str!("../../../fixtures/gempa-darat.json")));
    let mut tim_b = r.remove(&12).expect("tim B");
    let mut tim_a = r.remove(&11).expect("tim A");
    sinkron_penuh(&mut tim_a, &mut tim_b, 2_000);
    assert_eq!(tim_a.state, tim_b.state);

    let korban = &tim_a.state.korban[&id("CJ-0007")];
    assert!(korban.konflik_triase());
    assert_eq!(korban.kategori_sementara(), Some(KategoriTriase::Merah));
    assert_eq!(
        korban.penilaian().into_iter().collect::<Vec<_>>(),
        vec![KategoriTriase::Merah, KategoriTriase::Kuning]
    );
    assert!(korban.penanda.berisi(&PenandaRentan::LanjutUsia));

    let mut dokter = Replika::baru(ReplikaId(13));
    sinkron_penuh(&mut dokter, &mut tim_a, 2_100);
    let triase_ulang = dokter.catat(
        &Operasi::NilaiTriase {
            id: id("CJ-0007"),
            kategori: KategoriTriase::Merah,
        },
        2_200,
    );
    let bundle = Bundle::baru(
        triase_ulang.clone(),
        &dokter.state,
        &KebijakanPrioritas::default(),
    );
    assert_eq!(bundle.prioritas, Prioritas::P0);
    tim_b.terima(&triase_ulang, 2_300);
    assert!(!tim_b.state.korban[&id("CJ-0007")].konflik_triase());

    let laporan = ringkas(&tim_b.state);
    assert_eq!(laporan.total_korban, 2);
    assert_eq!(laporan.per_kategori["MERAH"], 1);
    assert_eq!(laporan.per_kategori["HIJAU"], 1);
    assert_eq!(laporan.per_wilayah["32.03.21.2001"], 1);
    assert_eq!(laporan.kelompok_rentan["LANJUT_USIA"], 1);
}

#[test]
fn banjir_bandang_kurir_sepuluh_bundle_mendahulukan_p0_p1() {
    let r = jalankan(&muat(include_str!("../../../fixtures/banjir-bandang.json")));
    let kebijakan = KebijakanPrioritas::default();
    let buffer: Vec<Bundle> = r
        .values()
        .flat_map(|rep| {
            rep.log()
                .map(|d| Bundle::baru(d.clone(), &rep.state, &kebijakan))
        })
        .collect();
    assert_eq!(buffer.len(), 23);
    let jumlah_penting = buffer
        .iter()
        .filter(|b| b.prioritas <= Prioritas::P1)
        .count();

    let hasil = evict(buffer, 10, 20_000);
    assert_eq!(hasil.simpan.len(), 10);
    assert!(jumlah_penting >= 10);
    assert!(hasil.simpan.iter().all(|b| b.prioritas <= Prioritas::P1));
    assert_eq!(hasil.simpan[0].prioritas, Prioritas::P0);
    let p0: Vec<_> = hasil
        .simpan
        .iter()
        .take_while(|b| b.prioritas == Prioritas::P0)
        .collect();
    assert_eq!(
        p0.len(),
        8,
        "enam penilaian kategori dan dua pembaruan lokasi korban MERAH"
    );
    assert_eq!(jumlah_penting, 15);

    let mut pusdalops = Replika::baru(ReplikaId(90));
    let paket = encode_paket(&hasil.simpan).expect("paket");
    let isi = decode_paket(&paket).expect("buka paket");
    assert!(isi.ditolak.is_empty());
    for b in &isi.bundle {
        pusdalops.terima(&b.delta, 30_000);
    }
    let laporan = ringkas(&pusdalops.state);
    assert_eq!(laporan.per_kategori["MERAH"], 2);
}

#[test]
fn kelompok_rentan_hijau_naik_ke_p1() {
    let mut posko = Replika::baru(ReplikaId(5));
    posko.catat(
        &Operasi::NilaiTriase {
            id: id("BB-0100"),
            kategori: KategoriTriase::Hijau,
        },
        1,
    );
    let d = posko.catat(
        &Operasi::TambahPenanda {
            id: id("BB-0100"),
            penanda: PenandaRentan::HamilMenyusui,
        },
        2,
    );
    let d_rutin = posko.catat(
        &Operasi::AturCatatan {
            id: id("BB-0100"),
            catatan: "luka lecet di lengan".into(),
        },
        3,
    );
    let kebijakan = KebijakanPrioritas::default();
    assert_eq!(
        Bundle::baru(d, &posko.state, &kebijakan).prioritas,
        Prioritas::P1
    );
    assert_eq!(
        Bundle::baru(d_rutin, &posko.state, &kebijakan).prioritas,
        Prioritas::P1
    );

    let mut lain = Replika::baru(ReplikaId(6));
    lain.catat(
        &Operasi::NilaiTriase {
            id: id("BB-0200"),
            kategori: KategoriTriase::Hijau,
        },
        1,
    );
    let rutin = lain.catat(
        &Operasi::AturNama {
            id: id("BB-0200"),
            nama: "Wati".into(),
        },
        2,
    );
    assert_eq!(
        Bundle::baru(rutin, &lain.state, &kebijakan).prioritas,
        Prioritas::P2
    );
}

#[test]
fn tsunami_pesisir_puskesmas_luring_72_jam_konvergen() {
    const JAM: u64 = 3_600_000;
    let mut pusdalops = Replika::baru(ReplikaId(100));
    let mut posko: Vec<Replika> = (1..=4).map(|i| Replika::baru(ReplikaId(200 + i))).collect();
    let mut puskesmas = Replika::baru(ReplikaId(300));

    let mut benih: u64 = 0x5EED_1A2B;
    let mut acak = |batas: u64| {
        benih = benih
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        (benih >> 33) % batas
    };
    let kategori = KategoriTriase::SEMUA;
    let status = StatusKorban::SEMUA;
    for i in 0..500_u64 {
        let p = usize::try_from(acak(4)).expect("indeks");
        let korban = id(&format!("TS-{:04}", acak(120)));
        let waktu = i * (72 * JAM / 500);
        let op = match acak(4) {
            0 => Operasi::NilaiTriase {
                id: korban,
                kategori: kategori[usize::try_from(acak(4)).expect("indeks")],
            },
            1 => Operasi::UbahStatus {
                id: korban,
                status: status[usize::try_from(acak(4)).expect("indeks")],
            },
            2 => Operasi::StokKeluar {
                kunci: KunciStok {
                    posko: format!("POSKO-PESISIR-{p}"),
                    barang: "AIR_BERSIH_L".into(),
                },
                jumlah: acak(50),
            },
            _ => Operasi::StokMasuk {
                kunci: KunciStok {
                    posko: format!("POSKO-PESISIR-{p}"),
                    barang: "AIR_BERSIH_L".into(),
                },
                jumlah: acak(80),
            },
        };
        let d = posko[p].catat(&op, waktu);
        pusdalops.terima(&d, waktu + 60_000);
    }
    assert_eq!(pusdalops.jumlah_delta(), 500);

    let mut kiriman: Vec<Delta> = pusdalops.log().cloned().collect();
    for i in (1..kiriman.len()).rev() {
        let j = usize::try_from(acak(i as u64 + 1)).expect("indeks");
        kiriman.swap(i, j);
    }
    for d in &kiriman {
        puskesmas.terima(d, 72 * JAM + 1);
    }
    assert_eq!(puskesmas.state, pusdalops.state);
    assert_eq!(puskesmas.ringkasan(), pusdalops.ringkasan());
}

#[test]
fn logistik_pengeluaran_serentak_menghasilkan_peringatan_defisit() {
    let beras = KunciStok {
        posko: "POSKO-KECAMATAN".into(),
        barang: "BERAS_KG".into(),
    };
    let mut gudang = Replika::baru(ReplikaId(1));
    let masuk = gudang.catat(
        &Operasi::StokMasuk {
            kunci: beras.clone(),
            jumlah: 100,
        },
        1,
    );
    let mut relawan = Replika::baru(ReplikaId(2));
    relawan.terima(&masuk, 2);

    let k1 = gudang.catat(
        &Operasi::StokKeluar {
            kunci: beras.clone(),
            jumlah: 70,
        },
        3,
    );
    let k2 = relawan.catat(
        &Operasi::StokKeluar {
            kunci: beras.clone(),
            jumlah: 60,
        },
        3,
    );
    assert_eq!(gudang.state.stok(&beras), 30);
    assert_eq!(relawan.state.stok(&beras), 40);
    gudang.terima(&k2, 4);
    relawan.terima(&k1, 4);
    assert_eq!(gudang.state, relawan.state);
    assert_eq!(gudang.state.stok(&beras), -30);
    let defisit = gudang.state.defisit();
    assert_eq!(defisit.len(), 1);
    assert_eq!(defisit[0].nilai, -30);
    assert_eq!(ringkas(&gudang.state).defisit, defisit);
}

#[test]
fn bundle_rusak_ditolak_tanpa_mengubah_state() {
    let mut posko = Replika::baru(ReplikaId(7));
    let d = posko.catat(
        &Operasi::NilaiTriase {
            id: id("PL-0001"),
            kategori: KategoriTriase::Merah,
        },
        5,
    );
    let mut bait = Bundle::baru(d, &posko.state, &KebijakanPrioritas::default())
        .encode()
        .expect("encode");
    let akhir = bait.len() - 1;
    bait[akhir] ^= 0x01;
    assert_eq!(Bundle::decode(&bait), Err(GalatBundle::HashTidakCocok));

    let paket = {
        let utuh = Bundle::baru(
            posko.log().next().expect("delta").clone(),
            &posko.state,
            &KebijakanPrioritas::default(),
        );
        encode_paket(&[utuh]).expect("paket")
    };
    let mut paket_rusak = paket.clone();
    let tengah = paket_rusak.len() / 2;
    paket_rusak[tengah] ^= 0xff;
    let penerima = Replika::baru(ReplikaId(8));
    let sebelum = penerima.state.clone();
    if let Ok(isi) = decode_paket(&paket_rusak) {
        assert!(isi.bundle.is_empty());
    }
    assert_eq!(penerima.state, sebelum);
}

#[test]
fn status_tidak_mundur_dan_permintaan_dapat_ditutup() {
    let mut a = Replika::baru(ReplikaId(1));
    let mut b = Replika::baru(ReplikaId(2));
    let k = id("ER-0003");
    let maju = a.catat(
        &Operasi::UbahStatus {
            id: k.clone(),
            status: StatusKorban::Dirujuk,
        },
        10,
    );
    let lama = b.catat(
        &Operasi::UbahStatus {
            id: k.clone(),
            status: StatusKorban::Dievakuasi,
        },
        20,
    );
    a.terima(&lama, 30);
    b.terima(&maju, 30);
    assert_eq!(
        a.state.korban[&k].status.nilai(),
        Some(&StatusKorban::Dirujuk)
    );
    assert_eq!(a.state, b.state);

    let p = triage_core::domain::Permintaan {
        posko: "POSKO-LERENG".into(),
        barang: "MASKER_N95".into(),
        jumlah: 200,
    };
    a.catat(&Operasi::AjukanPermintaan(p.clone()), 40);
    assert_eq!(ringkas(&a.state).permintaan_terbuka, 1);
    a.catat(&Operasi::TutupPermintaan(p), 50);
    assert_eq!(ringkas(&a.state).permintaan_terbuka, 0);
    assert_eq!(a.state.join(&b.state).permintaan.jumlah(), 0);
}

#[test]
fn csv_korban_memuat_konflik_dan_penanda() {
    let mut a = Replika::baru(ReplikaId(1));
    let mut b = Replika::baru(ReplikaId(2));
    let k = id("CJ-0100");
    let d1 = a.catat(
        &Operasi::NilaiTriase {
            id: k.clone(),
            kategori: KategoriTriase::Hijau,
        },
        1,
    );
    let d2 = b.catat(
        &Operasi::NilaiTriase {
            id: k.clone(),
            kategori: KategoriTriase::Kuning,
        },
        1,
    );
    a.terima(&d2, 2);
    b.terima(&d1, 2);
    a.catat(
        &Operasi::AturLokasi {
            id: k.clone(),
            lokasi: triage_core::domain::KodeWilayah("Desa Suka, Blok 2".into()),
        },
        3,
    );
    a.catat(
        &Operasi::TambahPenanda {
            id: k,
            penanda: PenandaRentan::Disabilitas,
        },
        4,
    );
    a.catat(
        &Operasi::NilaiTriase {
            id: id("CJ-0101"),
            kategori: KategoriTriase::Hitam,
        },
        5,
    );
    a.catat(
        &Operasi::UbahStatus {
            id: id("CJ-0102"),
            status: StatusKorban::Ditemukan,
        },
        6,
    );
    let csv = korban_csv(&a.state);
    let baris: Vec<&str> = csv.split("\r\n").filter(|b| !b.is_empty()).collect();
    assert_eq!(baris.len(), 4);
    assert_eq!(
        baris[1],
        "CJ-0100,KUNING,KUNING|HIJAU,YA,,\"Desa Suka, Blok 2\",DISABILITAS"
    );
    assert_eq!(baris[2], "CJ-0101,HITAM,HITAM,TIDAK,,,");
    assert_eq!(baris[3], "CJ-0102,BELUM_DINILAI,,TIDAK,DITEMUKAN,,");
    let r = ringkas(&a.state);
    assert_eq!(r.konflik_triase, 1);
    assert_eq!(r.per_kategori["BELUM_DINILAI"], 1);
    assert_eq!(r.per_wilayah["TANPA_WILAYAH"], 2);
    assert_eq!(r.per_status["DITEMUKAN"], 1);
}

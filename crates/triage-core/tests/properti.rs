//! Pengujian berbasis properti P1–P10 (lihat README, bagian Pengujian).
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::BTreeMap;

use proptest::prelude::*;
use triage_core::bundle::{Bundle, KebijakanPrioritas, Prioritas, evict};
use triage_core::crdt::{Lattice, LwwRegister, MaxLattice, MvRegister, OrSet, PnCounter};
use triage_core::domain::{
    IdKartu, KategoriTriase, KodeWilayah, KunciStok, PenandaRentan, Permintaan, StatusKorban,
};
use triage_core::state::{Operasi, TriageState};
use triage_core::sync::{Delta, IdDelta, Replika};
use triage_core::{Hlc, ReplikaId};

// ---------------------------------------------------------------------------------------------
// Generator
// ---------------------------------------------------------------------------------------------

fn arb_id() -> impl Strategy<Value = IdKartu> {
    (0_u8..4).prop_map(|n| IdKartu(format!("JTM-{n:03}")))
}

fn arb_kategori() -> impl Strategy<Value = KategoriTriase> {
    prop::sample::select(KategoriTriase::SEMUA.to_vec())
}

fn arb_status() -> impl Strategy<Value = StatusKorban> {
    prop::sample::select(StatusKorban::SEMUA.to_vec())
}

fn arb_penanda() -> impl Strategy<Value = PenandaRentan> {
    prop::sample::select(PenandaRentan::SEMUA.to_vec())
}

fn arb_kunci() -> impl Strategy<Value = KunciStok> {
    (
        prop::sample::select(vec!["POSKO-SUKAMAJU", "POSKO-CIBEBER"]),
        prop::sample::select(vec!["AIR_BERSIH_L", "OBAT_PARASETAMOL", "BERAS_KG"]),
    )
        .prop_map(|(p, b)| KunciStok {
            posko: p.to_owned(),
            barang: b.to_owned(),
        })
}

fn arb_permintaan() -> impl Strategy<Value = Permintaan> {
    (arb_kunci(), 1_u64..5).prop_map(|(k, j)| Permintaan {
        posko: k.posko,
        barang: k.barang,
        jumlah: j * 10,
    })
}

fn arb_operasi() -> impl Strategy<Value = Operasi> {
    prop_oneof![
        3 => (arb_id(), arb_kategori()).prop_map(|(id, kategori)| Operasi::NilaiTriase { id, kategori }),
        2 => (arb_id(), arb_status()).prop_map(|(id, status)| Operasi::UbahStatus { id, status }),
        1 => (arb_id(), 0_u8..3).prop_map(|(id, w)| Operasi::AturLokasi {
            id,
            lokasi: KodeWilayah(format!("32.03.0{w}")),
        }),
        1 => (arb_id(), "[a-z]{0,6}").prop_map(|(id, nama)| Operasi::AturNama { id, nama }),
        1 => (arb_id(), "[a-z ]{0,8}").prop_map(|(id, catatan)| Operasi::AturCatatan { id, catatan }),
        2 => (arb_id(), arb_penanda()).prop_map(|(id, penanda)| Operasi::TambahPenanda { id, penanda }),
        1 => (arb_id(), arb_penanda()).prop_map(|(id, penanda)| Operasi::HapusPenanda { id, penanda }),
        2 => (arb_kunci(), 0_u64..100).prop_map(|(kunci, jumlah)| Operasi::StokMasuk { kunci, jumlah }),
        2 => (arb_kunci(), 0_u64..100).prop_map(|(kunci, jumlah)| Operasi::StokKeluar { kunci, jumlah }),
        1 => arb_permintaan().prop_map(Operasi::AjukanPermintaan),
        1 => arb_permintaan().prop_map(Operasi::TutupPermintaan),
    ]
}

/// Peristiwa simulasi antar-replika: mutasi lokal atau sinkronisasi penuh satu arah.
#[derive(Debug, Clone)]
enum Peristiwa<V> {
    Tulis(usize, V),
    Sinkron(usize, usize),
}

fn arb_peristiwa<V: std::fmt::Debug + Clone + 'static>(
    nilai: impl Strategy<Value = V> + 'static,
    n: usize,
    maks: usize,
) -> impl Strategy<Value = Vec<Peristiwa<V>>> {
    prop::collection::vec(
        prop_oneof![
            3 => (0..n, nilai).prop_map(|(r, v)| Peristiwa::Tulis(r, v)),
            1 => (0..n, 0..n).prop_map(|(a, b)| Peristiwa::Sinkron(a, b)),
        ],
        0..maks,
    )
}

/// Menjalankan peristiwa pada `n` replika bertipe `S` dan mengembalikan state akhir tiap replika.
fn simulasi<S, V>(
    n: usize,
    peristiwa: &[Peristiwa<V>],
    mutator: impl Fn(&S, ReplikaId, &V, u64) -> S,
) -> Vec<S>
where
    S: Lattice + Clone + Default,
{
    let mut replika = vec![S::default(); n];
    for (langkah, p) in peristiwa.iter().enumerate() {
        match p {
            Peristiwa::Tulis(r, v) => {
                let id = ReplikaId(u32::try_from(*r).unwrap() + 1);
                let delta = mutator(&replika[*r], id, v, langkah as u64 + 1);
                replika[*r].join_mut(&delta);
            }
            Peristiwa::Sinkron(a, b) => {
                let sumber = replika[*a].clone();
                replika[*b].join_mut(&sumber);
            }
        }
    }
    replika
}

fn tiga<S: Clone>(v: &[S]) -> (S, S, S) {
    (v[0].clone(), v[1].clone(), v[2].clone())
}

fn hukum_join<S: Lattice + Clone + PartialEq + std::fmt::Debug>(a: &S, b: &S, c: &S) {
    // P1 komutatif
    assert_eq!(a.join(b), b.join(a), "P1 komutatif");
    // P2 asosiatif
    assert_eq!(a.join(b).join(c), a.join(&b.join(c)), "P2 asosiatif");
    // P3 idempoten
    assert_eq!(a.join(a), a.clone(), "P3 idempoten");
}

fn mut_triage(s: &TriageState, r: ReplikaId, op: &Operasi, t: u64) -> TriageState {
    s.delta(
        r,
        Hlc {
            waktu_ms: t,
            logis: 0,
            replika: r,
        },
        op,
    )
}

fn mut_lww(_: &LwwRegister<u8>, r: ReplikaId, v: &u8, t: u64) -> LwwRegister<u8> {
    LwwRegister::tulis(
        Hlc {
            waktu_ms: t / 3,
            logis: 0,
            replika: r,
        },
        *v,
    )
}

fn mut_mv(s: &MvRegister<u8>, r: ReplikaId, v: &u8, _: u64) -> MvRegister<u8> {
    s.tulis(r, *v)
}

fn mut_orset(s: &OrSet<u8>, r: ReplikaId, v: &(bool, u8), _: u64) -> OrSet<u8> {
    if v.0 { s.tambah(r, v.1) } else { s.hapus(&v.1) }
}

fn mut_pn(s: &PnCounter, r: ReplikaId, v: &(bool, u64), _: u64) -> PnCounter {
    if v.0 {
        s.tambah(r, v.1)
    } else {
        s.kurang(r, v.1)
    }
}

fn mut_max(_: &MaxLattice<u8>, _: ReplikaId, v: &u8, _: u64) -> MaxLattice<u8> {
    MaxLattice::dari(*v)
}

fn arb_bundle_buffer() -> impl Strategy<Value = Vec<Bundle>> {
    prop::collection::vec(
        (
            prop::sample::select(vec![Prioritas::P0, Prioritas::P1, Prioritas::P2]),
            0_u64..1_000,
            0_u64..2_000,
        ),
        0..30,
    )
    .prop_map(|isi| {
        isi.into_iter()
            .enumerate()
            .map(|(i, (prioritas, dibuat_ms, umur))| Bundle {
                prioritas,
                dibuat_ms,
                kedaluwarsa_ms: dibuat_ms + umur,
                delta: Delta {
                    id: IdDelta {
                        asal: ReplikaId(9),
                        urut: i as u64 + 1,
                    },
                    stempel: Hlc::awal(ReplikaId(9)),
                    isi: TriageState::default(),
                },
            })
            .collect()
    })
}

// ---------------------------------------------------------------------------------------------
// Properti
// ---------------------------------------------------------------------------------------------

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    /// P1–P3 untuk `TriageState`.
    #[test]
    fn p1_p3_hukum_join_triage_state(ev in arb_peristiwa(arb_operasi(), 3, 40)) {
        let (a, b, c) = tiga(&simulasi(3, &ev, mut_triage));
        hukum_join(&a, &b, &c);
    }

    /// P1–P3 untuk setiap tipe CRDT dasar.
    #[test]
    fn p1_p3_hukum_join_crdt_dasar(
        ev_lww in arb_peristiwa(0_u8..5, 3, 25),
        ev_mv in arb_peristiwa(0_u8..5, 3, 25),
        ev_or in arb_peristiwa((any::<bool>(), 0_u8..4), 3, 25),
        ev_pn in arb_peristiwa((any::<bool>(), 0_u64..50), 3, 25),
        ev_max in arb_peristiwa(0_u8..10, 3, 25),
    ) {
        let (a, b, c) = tiga(&simulasi(3, &ev_lww, mut_lww));
        hukum_join(&a, &b, &c);
        let (a, b, c) = tiga(&simulasi(3, &ev_mv, mut_mv));
        hukum_join(&a, &b, &c);
        let (a, b, c) = tiga(&simulasi(3, &ev_or, mut_orset));
        hukum_join(&a, &b, &c);
        let (a, b, c) = tiga(&simulasi(3, &ev_pn, mut_pn));
        hukum_join(&a, &b, &c);
        let (a, b, c) = tiga(&simulasi(3, &ev_max, mut_max));
        hukum_join(&a, &b, &c);
    }

    /// P4 konvergensi: 3–5 replika, urutan kirim acak, duplikasi, dan penundaan.
    #[test]
    fn p4_konvergensi_replika(
        n in 3_usize..=5,
        ops in prop::collection::vec((0_usize..5, arb_operasi(), 0_u64..5_000), 1..40),
        sinkron_sela in prop::collection::vec((0_usize..5, 0_usize..5), 0..6),
        acak in any::<u64>(),
    ) {
        let mut replika: Vec<Replika> =
            (0..n).map(|i| Replika::baru(ReplikaId(u32::try_from(i).unwrap() + 1))).collect();
        for (i, (r, op, t)) in ops.iter().enumerate() {
            replika[r % n].catat(op, *t);
            if let Some((a, b)) = sinkron_sela.get(i) {
                let kirim: Vec<Delta> = replika[a % n].log().cloned().collect();
                for d in &kirim {
                    replika[b % n].terima(d, *t);
                }
            }
        }
        let mut semua: Vec<Delta> = replika.iter().flat_map(|r| r.log().cloned()).collect();
        semua.extend(semua.clone());
        let mut benih = acak;
        for rep in &mut replika {
            let mut urutan = semua.clone();
            for i in (1..urutan.len()).rev() {
                benih = benih.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
                let j = usize::try_from(benih >> 33).unwrap() % (i + 1);
                urutan.swap(i, j);
            }
            for d in &urutan {
                rep.terima(d, 10_000);
            }
        }
        for rep in &replika[1..] {
            prop_assert_eq!(&rep.state, &replika[0].state);
        }
    }

    /// P5 ekuivalensi delta: menerima seluruh delta sama dengan join state penuh.
    #[test]
    fn p5_ekuivalensi_delta(
        ops_a in prop::collection::vec(arb_operasi(), 0..25),
        ops_b in prop::collection::vec(arb_operasi(), 0..25),
    ) {
        let mut a = Replika::baru(ReplikaId(1));
        let mut b = Replika::baru(ReplikaId(2));
        for (i, op) in ops_a.iter().enumerate() { a.catat(op, i as u64); }
        for (i, op) in ops_b.iter().enumerate() { b.catat(op, i as u64); }
        let harapan = a.state.join(&b.state);
        let dari_delta = b.log().fold(TriageState::default(), |acc, d| acc.join(&d.isi));
        prop_assert_eq!(&dari_delta, &b.state);
        let kirim: Vec<Delta> = b.delta_untuk(&a.ringkasan()).into_iter().cloned().collect();
        for d in &kirim { a.terima(d, 100); }
        prop_assert_eq!(&a.state, &harapan);
    }

    /// P6 round-trip encode/decode dan hash stabil; satu bait berubah membuat bundle ditolak.
    #[test]
    fn p6_round_trip_bundle(
        ops in prop::collection::vec(arb_operasi(), 1..15),
        posisi in any::<prop::sample::Index>(),
    ) {
        let mut r = Replika::baru(ReplikaId(4));
        let kebijakan = KebijakanPrioritas::default();
        for (i, op) in ops.iter().enumerate() {
            let d = r.catat(op, 1_000 + i as u64);
            let b = Bundle::baru(d, &r.state, &kebijakan);
            let bait = b.encode().unwrap();
            let kembali = Bundle::decode(&bait).unwrap();
            prop_assert_eq!(&kembali, &b);
            prop_assert_eq!(kembali.encode().unwrap(), bait.clone());
            let mut rusak = bait.clone();
            let i_rusak = 36 + posisi.index(rusak.len() - 36);
            rusak[i_rusak] ^= 0x5a;
            prop_assert!(Bundle::decode(&rusak).is_err());
        }
    }

    /// P7 eviction: kapasitas dipatuhi, kedaluwarsa dibuang lebih dulu, prioritas tinggi tidak
    /// diusir selama masih ada bundle berprioritas lebih rendah, dan yang tertua dibuang dulu.
    #[test]
    fn p7_eviction(buffer in arb_bundle_buffer(), kapasitas in 0_usize..15, sekarang in 0_u64..2_500) {
        let jumlah = buffer.len();
        let hasil = evict(buffer, kapasitas, sekarang);
        prop_assert!(hasil.simpan.len() <= kapasitas);
        prop_assert_eq!(hasil.simpan.len() + hasil.buang.len(), jumlah);
        prop_assert!(hasil.simpan.iter().all(|b| !b.kedaluwarsa(sekarang)));
        for b in hasil.buang.iter().filter(|b| !b.kedaluwarsa(sekarang)) {
            for k in &hasil.simpan {
                prop_assert!(k.prioritas <= b.prioritas);
                if k.prioritas == b.prioritas {
                    prop_assert!(k.dibuat_ms >= b.dibuat_ms);
                }
            }
        }
        for pasangan in hasil.simpan.windows(2) {
            prop_assert!((pasangan[0].prioritas, pasangan[0].dibuat_ms) <= (pasangan[1].prioritas, pasangan[1].dibuat_ms));
        }
    }

    /// P8 HLC monoton per replika untuk masukan waktu fisik apa pun, termasuk jam mundur.
    #[test]
    fn p8_hlc_monoton(
        langkah in prop::collection::vec(
            (any::<bool>(), 0_u64..10_000, 0_u64..10_000, 0_u32..5),
            1..60,
        )
    ) {
        let mut jam = Hlc::awal(ReplikaId(1));
        for (terima, fisik, waktu_jauh, logis_jauh) in langkah {
            let berikut = if terima {
                let jauh = Hlc { waktu_ms: waktu_jauh, logis: logis_jauh, replika: ReplikaId(2) };
                let b = jam.terima(jauh, fisik);
                prop_assert!((b.waktu_ms, b.logis) > (jauh.waktu_ms, jauh.logis));
                b
            } else {
                jam.tick(fisik)
            };
            prop_assert!(berikut > jam);
            prop_assert!(berikut.waktu_ms >= fisik);
            prop_assert_eq!(berikut.replika, ReplikaId(1));
            jam = berikut;
        }
    }

    /// P9 nilai PN-Counter = total masuk − total keluar, apa pun urutan terimanya.
    #[test]
    fn p9_pn_counter_tak_bergantung_urutan(
        ops in prop::collection::vec((0_u32..4, any::<bool>(), 0_u64..1_000), 0..40),
        acak in any::<u64>(),
    ) {
        let mut lokal: BTreeMap<u32, PnCounter> = BTreeMap::new();
        let mut delta = Vec::new();
        let mut harapan: i128 = 0;
        for (r, masuk, jumlah) in &ops {
            let c = lokal.entry(*r).or_default();
            let d = if *masuk { c.tambah(ReplikaId(*r), *jumlah) } else { c.kurang(ReplikaId(*r), *jumlah) };
            c.join_mut(&d);
            delta.push(d);
            harapan += if *masuk { i128::from(*jumlah) } else { -i128::from(*jumlah) };
        }
        let mut benih = acak;
        for i in (1..delta.len()).rev() {
            benih = benih.wrapping_mul(2_862_933_555_777_941_757).wrapping_add(3_037_000_493);
            let j = usize::try_from(benih >> 33).unwrap() % (i + 1);
            delta.swap(i, j);
        }
        let gabung = delta.iter().fold(PnCounter::default(), |acc, d| acc.join(d));
        prop_assert_eq!(gabung.nilai(), harapan);
    }

    /// P10 status korban tidak pernah turun setelah join.
    #[test]
    fn p10_status_monoton(ev in arb_peristiwa(arb_operasi(), 3, 40), lain in arb_peristiwa(arb_operasi(), 3, 40)) {
        let a = simulasi(3, &ev, mut_triage);
        let b = simulasi(3, &lain, mut_triage);
        for (x, y) in a.iter().zip(&b) {
            let hasil = x.join(y);
            for (id, k) in &x.korban {
                prop_assert!(hasil.korban[id].status.nilai() >= k.status.nilai());
            }
            for (id, k) in &y.korban {
                prop_assert!(hasil.korban[id].status.nilai() >= k.status.nilai());
            }
        }
    }

    /// Properti pendukung: klasifikasi START total dan korban yang dapat berjalan selalu HIJAU.
    #[test]
    fn start_total_dan_berjalan_hijau(
        berjalan in any::<bool>(), napas in any::<bool>(), reposisi in any::<bool>(),
        laju in 0_u16..80, nadi in any::<bool>(), kapiler in 0_u16..60, perintah in any::<bool>(),
    ) {
        use triage_core::domain::{ObservasiStart, klasifikasi_start};
        let o = ObservasiStart {
            dapat_berjalan: berjalan,
            bernapas_spontan: napas,
            bernapas_setelah_jalan_napas_dibuka: reposisi,
            laju_napas_per_menit: laju,
            nadi_radial_teraba: nadi,
            pengisian_kapiler_ds: kapiler,
            mengikuti_perintah_sederhana: perintah,
        };
        let k = klasifikasi_start(&o);
        prop_assert!(KategoriTriase::SEMUA.contains(&k));
        if berjalan { prop_assert_eq!(k, KategoriTriase::Hijau); }
        if !berjalan && !napas && !reposisi { prop_assert_eq!(k, KategoriTriase::Hitam); }
    }
}

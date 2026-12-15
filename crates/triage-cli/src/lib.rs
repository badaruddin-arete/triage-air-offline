//! Adapter baris perintah untuk laptop posko.
//!
//! Berkas replika disimpan dalam CBOR. Paket untuk kurir atau peer ditukar sebagai berkas
//! `.paket`, dan ringkasan sinkron sebagai berkas `.ringkasan`.

use std::fmt;
use std::fs;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

use clap::{
    ArgAction, ArgGroup, Args, CommandFactory, FromArgMatches, Parser, Subcommand, ValueEnum,
};
use triage_core::ReplikaId;
use triage_core::bundle::{BATAS_UKURAN_PAKET, KebijakanPrioritas};
use triage_core::domain::{
    BATAS_LAJU_NAPAS, IdKartu, KategoriTriase, KodeWilayah, KunciStok, ObservasiStart,
    PenandaRentan, Permintaan, StatusKorban, klasifikasi_start,
};
use triage_core::laporan::{daftar_korban, korban_csv, ringkas};
use triage_core::pertukaran::{siapkan_paket, terapkan_paket};
use triage_core::state::Operasi;
use triage_core::sync::{BATAS_UKURAN_RINGKASAN, Replika, ringkasan_dari_bait, ringkasan_ke_bait};

/// Pencatatan triase korban dan logistik bencana tanpa jaringan.
#[derive(Debug, Parser)]
#[command(
    name = "triage",
    version,
    disable_help_flag = true,
    disable_version_flag = true
)]
pub struct Cli {
    /// Menampilkan bantuan.
    #[arg(short = 'h', long = "help", global = true, action = ArgAction::Help)]
    bantuan: Option<bool>,
    /// Menampilkan versi.
    #[arg(short = 'V', long = "version", action = ArgAction::Version)]
    versi: Option<bool>,
    /// Berkas replika perangkat ini.
    #[arg(long, global = true, default_value = "replika.tao")]
    pub berkas: PathBuf,
    #[command(subcommand)]
    pub perintah: Perintah,
}

#[derive(Debug, Subcommand)]
pub enum Perintah {
    /// Membuat berkas replika baru.
    Init {
        /// Nomor replika unik untuk perangkat ini.
        #[arg(long)]
        replika: u32,
    },
    /// Mencatat kategori triase korban.
    Triase(ArgTriase),
    /// Mengubah status penanganan korban (Pasal 52 UU 24/2007).
    Status {
        /// Nomor kartu triase korban.
        id: String,
        /// Status penanganan baru; status hanya dapat bergerak maju.
        status: KodeStatus,
    },
    /// Mengatur kode wilayah lokasi korban.
    Lokasi {
        /// Nomor kartu triase korban.
        id: String,
        /// Kode wilayah administrasi, misalnya 32.03.21.2001.
        kode_wilayah: String,
    },
    /// Menambah atau menghapus penanda kelompok rentan (Pasal 55 ayat 2 UU 24/2007).
    Penanda {
        /// Nomor kartu triase korban.
        id: String,
        /// Kelompok rentan.
        penanda: KodePenanda,
        /// Menghapus penanda alih-alih menambah.
        #[arg(long)]
        hapus: bool,
    },
    /// Mencatat barang masuk atau keluar di posko.
    Stok(ArgStok),
    /// Mengajukan atau menutup permintaan logistik.
    Permintaan {
        /// Kode posko peminta.
        posko: String,
        /// Kode barang.
        barang: String,
        /// Jumlah yang diminta.
        jumlah: u64,
        /// Menutup permintaan yang sama karena sudah terpenuhi.
        #[arg(long)]
        tutup: bool,
    },
    /// Menulis ringkasan sinkron perangkat ini untuk diberikan ke peer.
    RingkasanSinkron {
        /// Berkas tujuan ringkasan.
        #[arg(long)]
        keluar: PathBuf,
    },
    /// Menyiapkan paket berisi delta yang belum dimiliki peer.
    Ekspor {
        /// Berkas ringkasan sinkron milik peer.
        #[arg(long)]
        ringkasan_peer: PathBuf,
        /// Jumlah maksimum bundle yang dapat dibawa kurir.
        #[arg(long, default_value_t = 500)]
        kapasitas: usize,
        /// Berkas tujuan paket.
        #[arg(long)]
        keluar: PathBuf,
    },
    /// Menerapkan paket dari peer atau kurir.
    Impor {
        /// Berkas paket.
        paket: PathBuf,
    },
    /// Mencetak laporan pengkajian cepat.
    Laporan {
        /// Format keluaran.
        #[arg(long, value_enum, default_value_t = FormatLaporan::Json)]
        format: FormatLaporan,
    },
}

#[derive(Debug, Clone, Args)]
#[command(group(ArgGroup::new("cara").required(true).args(["kategori", "start"])))]
pub struct ArgTriase {
    /// Nomor kartu triase korban.
    pub id: String,
    /// Kategori yang ditetapkan petugas.
    #[arg(long, value_enum)]
    pub kategori: Option<KodeKategori>,
    /// Menghitung kategori dengan algoritme START dari observasi lapangan.
    #[arg(long)]
    pub start: bool,
    /// Korban dapat berjalan sendiri.
    #[arg(long)]
    pub dapat_berjalan: bool,
    /// Korban tidak bernapas spontan.
    #[arg(long)]
    pub tidak_bernapas: bool,
    /// Korban bernapas setelah jalan napas dibuka.
    #[arg(long)]
    pub bernapas_setelah_jalan_napas_dibuka: bool,
    /// Laju napas per menit.
    #[arg(long)]
    pub laju_napas: Option<u16>,
    /// Nadi radial tidak teraba.
    #[arg(long)]
    pub tanpa_nadi_radial: bool,
    /// Waktu pengisian kapiler dalam desidetik (20 = 2 detik).
    #[arg(long)]
    pub kapiler_ds: Option<u16>,
    /// Korban tidak dapat mengikuti perintah sederhana.
    #[arg(long)]
    pub tidak_mengikuti_perintah: bool,
}

#[derive(Debug, Args)]
#[command(group(ArgGroup::new("arah").required(true).args(["masuk", "keluar"])))]
pub struct ArgStok {
    /// Kode posko.
    pub posko: String,
    /// Kode barang, misalnya AIR_BERSIH_L.
    pub barang: String,
    /// Jumlah barang masuk.
    #[arg(long)]
    pub masuk: Option<u64>,
    /// Jumlah barang keluar.
    #[arg(long)]
    pub keluar: Option<u64>,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
#[value(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum KodeKategori {
    Merah,
    Kuning,
    Hijau,
    Hitam,
}

impl From<KodeKategori> for KategoriTriase {
    fn from(k: KodeKategori) -> Self {
        match k {
            KodeKategori::Merah => Self::Merah,
            KodeKategori::Kuning => Self::Kuning,
            KodeKategori::Hijau => Self::Hijau,
            KodeKategori::Hitam => Self::Hitam,
        }
    }
}

#[derive(Debug, Clone, Copy, ValueEnum)]
#[value(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum KodeStatus {
    Ditemukan,
    Dievakuasi,
    Dirawat,
    Dirujuk,
}

impl From<KodeStatus> for StatusKorban {
    fn from(k: KodeStatus) -> Self {
        match k {
            KodeStatus::Ditemukan => Self::Ditemukan,
            KodeStatus::Dievakuasi => Self::Dievakuasi,
            KodeStatus::Dirawat => Self::Dirawat,
            KodeStatus::Dirujuk => Self::Dirujuk,
        }
    }
}

#[derive(Debug, Clone, Copy, ValueEnum)]
#[value(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum KodePenanda {
    BayiBalitaAnak,
    HamilMenyusui,
    Disabilitas,
    LanjutUsia,
}

impl From<KodePenanda> for PenandaRentan {
    fn from(k: KodePenanda) -> Self {
        match k {
            KodePenanda::BayiBalitaAnak => Self::BayiBalitaAnak,
            KodePenanda::HamilMenyusui => Self::HamilMenyusui,
            KodePenanda::Disabilitas => Self::Disabilitas,
            KodePenanda::LanjutUsia => Self::LanjutUsia,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum FormatLaporan {
    Json,
    Csv,
    KorbanJson,
}

const TEMPLAT_BANTUAN: &str = "{about-with-newline}\nPenggunaan: {usage}\n\n{all-args}{after-help}";

/// Mengganti keterangan "possible values" dan "default" bawaan clap dengan teks Indonesia.
fn keterangan_nilai(a: clap::Arg) -> clap::Arg {
    if !a.get_action().takes_values() {
        return a;
    }
    let pilihan: Vec<String> = a
        .get_possible_values()
        .iter()
        .filter(|p| !p.is_hide_set())
        .map(|p| p.get_name().to_owned())
        .collect();
    let bawaan: Vec<String> = a
        .get_default_values()
        .iter()
        .map(|v| v.to_string_lossy().into_owned())
        .collect();
    if pilihan.is_empty() && bawaan.is_empty() {
        return a;
    }
    let mut teks = a.get_help().map(ToString::to_string).unwrap_or_default();
    if !bawaan.is_empty() {
        teks.push_str(&format!(" [bawaan: {}]", bawaan.join(", ")));
    }
    if !pilihan.is_empty() {
        teks.push_str(&format!(" [pilihan: {}]", pilihan.join(", ")));
    }
    a.hide_possible_values(true)
        .hide_default_value(true)
        .help(teks.trim_start().to_owned())
}

fn terjemahkan(cmd: clap::Command) -> clap::Command {
    cmd.help_template(TEMPLAT_BANTUAN)
        .disable_help_subcommand(true)
        .subcommand_help_heading("Perintah")
        .subcommand_value_name("PERINTAH")
        .mut_args({
            let mut urutan_posisi = 0_usize;
            move |a| {
                let a = keterangan_nilai(a);
                if a.is_positional() {
                    urutan_posisi += 1;
                    a.help_heading("Argumen").display_order(urutan_posisi)
                } else {
                    a.help_heading("Opsi")
                }
            }
        })
        .mut_subcommands(terjemahkan)
}

/// Mengganti token `[OPTIONS]` bawaan clap pada baris penggunaan dengan `[OPSI]`.
///
/// clap menyusun baris penggunaan setelah perintah dibangun, sehingga teksnya dirender
/// terlebih dahulu lalu dipasang kembali sebagai baris penggunaan tetap.
fn timpa_penggunaan(mut cmd: clap::Command) -> clap::Command {
    cmd.build();
    pasang_penggunaan(cmd)
}

fn pasang_penggunaan(mut cmd: clap::Command) -> clap::Command {
    let baris = cmd.render_usage().to_string();
    let baris = baris
        .strip_prefix("Usage: ")
        .unwrap_or(&baris)
        .replace("[OPTIONS]", "[OPSI]");
    let anak: Vec<String> = cmd
        .get_subcommands()
        .map(|c| c.get_name().to_owned())
        .collect();
    anak.iter().fold(cmd.override_usage(baris), |c, nama| {
        c.mut_subcommand(nama, pasang_penggunaan)
    })
}

/// Membaca argumen baris perintah dengan teks bantuan berbahasa Indonesia.
///
/// # Errors
/// Galat clap bila argumen tidak valid, termasuk permintaan bantuan atau versi.
pub fn urai_argumen<I, T>(argumen: I) -> Result<Cli, clap::Error>
where
    I: IntoIterator<Item = T>,
    T: Into<std::ffi::OsString> + Clone,
{
    let mut cmd = timpa_penggunaan(terjemahkan(Cli::command()));
    let cocok = cmd.try_get_matches_from_mut(argumen)?;
    Cli::from_arg_matches(&cocok).map_err(|e| e.format(&mut cmd))
}

/// Menyusun pesan galat argumen berbahasa Indonesia dari galat clap.
///
/// Mengembalikan `None` untuk permintaan bantuan dan versi, yang tetap dicetak oleh clap.
#[must_use]
pub fn pesan_galat_argumen(e: &clap::Error) -> Option<String> {
    use clap::error::{ContextKind, ContextValue, ErrorKind};

    let konteks = |jenis: ContextKind| -> String {
        match e.get(jenis) {
            Some(ContextValue::String(s)) => s.clone(),
            Some(ContextValue::Strings(v)) => v.join(", "),
            Some(ContextValue::StyledStr(s)) => s.to_string(),
            Some(ContextValue::StyledStrs(v)) => v
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(", "),
            Some(ContextValue::Number(n)) => n.to_string(),
            _ => String::new(),
        }
    };
    let argumen = konteks(ContextKind::InvalidArg);
    let pesan = match e.kind() {
        ErrorKind::DisplayHelp | ErrorKind::DisplayVersion => return None,
        ErrorKind::InvalidValue => {
            let nilai = konteks(ContextKind::InvalidValue);
            let pilihan = konteks(ContextKind::ValidValue);
            if pilihan.is_empty() {
                format!("nilai '{nilai}' tidak valid untuk {argumen}")
            } else {
                format!("nilai '{nilai}' tidak valid untuk {argumen}; pilihan: {pilihan}")
            }
        }
        ErrorKind::ValueValidation => format!(
            "nilai '{}' tidak valid untuk {argumen}",
            konteks(ContextKind::InvalidValue)
        ),
        ErrorKind::UnknownArgument => format!("argumen '{argumen}' tidak dikenal"),
        ErrorKind::InvalidSubcommand => format!(
            "perintah '{}' tidak dikenal",
            konteks(ContextKind::InvalidSubcommand)
        ),
        ErrorKind::MissingRequiredArgument => format!("argumen wajib belum diisi: {argumen}"),
        ErrorKind::ArgumentConflict => format!(
            "{argumen} tidak dapat dipakai bersama {}",
            konteks(ContextKind::PriorArg)
        ),
        ErrorKind::MissingSubcommand | ErrorKind::DisplayHelpOnMissingArgumentOrSubcommand => {
            "perintah belum diberikan".into()
        }
        ErrorKind::TooManyValues | ErrorKind::WrongNumberOfValues | ErrorKind::TooFewValues => {
            format!("jumlah nilai untuk {argumen} tidak sesuai")
        }
        _ => "argumen tidak valid".into(),
    };
    Some(format!(
        "{pesan}\nJalankan 'triage --help' untuk melihat cara pakai."
    ))
}

/// Galat yang ditampilkan kepada petugas.
#[derive(Debug)]
pub enum GalatCli {
    BerkasSudahAda(PathBuf),
    Berkas(PathBuf, io::Error),
    Data(String),
    Masukan(String),
}

impl fmt::Display for GalatCli {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BerkasSudahAda(p) => write!(
                f,
                "berkas {} sudah ada; gunakan berkas lain agar replika lama tidak tertimpa",
                p.display()
            ),
            Self::Berkas(p, e) => write!(f, "gagal mengakses {}: {e}", p.display()),
            Self::Data(pesan) => write!(f, "data tidak valid: {pesan}"),
            Self::Masukan(pesan) => write!(f, "masukan tidak valid: {pesan}"),
        }
    }
}

impl std::error::Error for GalatCli {}

/// Membaca berkas dari peer atau kurir tanpa memuat lebih dari `batas` bait ke memori.
fn baca_terbatas(path: &Path, batas: usize) -> Result<Vec<u8>, GalatCli> {
    let galat = |e| GalatCli::Berkas(path.to_owned(), e);
    let berkas = fs::File::open(path).map_err(galat)?;
    let batas_baca = u64::try_from(batas).unwrap_or(u64::MAX).saturating_add(1);
    let mut isi = Vec::new();
    berkas
        .take(batas_baca)
        .read_to_end(&mut isi)
        .map_err(galat)?;
    if isi.len() > batas {
        return Err(GalatCli::Masukan(format!(
            "{} melebihi batas ukuran {batas} bait",
            path.display()
        )));
    }
    Ok(isi)
}

/// Menulis ke berkas sementara, memaksa isinya ke media penyimpanan, lalu mengganti nama,
/// agar berkas lama tetap utuh bila perangkat mati di tengah penulisan.
fn tulis_atomik(path: &Path, isi: &[u8]) -> Result<(), GalatCli> {
    let mut sementara = path.as_os_str().to_owned();
    sementara.push(".sementara");
    let sementara = PathBuf::from(sementara);
    let galat = |e| GalatCli::Berkas(sementara.clone(), e);
    let mut berkas = fs::File::create(&sementara).map_err(galat)?;
    berkas.write_all(isi).map_err(galat)?;
    berkas.sync_all().map_err(galat)?;
    drop(berkas);
    fs::rename(&sementara, path).map_err(|e| GalatCli::Berkas(path.to_owned(), e))
}

fn muat_replika(path: &Path) -> Result<Replika, GalatCli> {
    Replika::dari_bait(&fs::read(path).map_err(|e| GalatCli::Berkas(path.to_owned(), e))?)
        .map_err(|e| GalatCli::Data(e.0))
}

fn simpan_replika(path: &Path, r: &Replika) -> Result<(), GalatCli> {
    tulis_atomik(path, &r.ke_bait().map_err(|e| GalatCli::Data(e.0))?)
}

fn id_kartu(id: &str) -> Result<IdKartu, GalatCli> {
    let bersih = id.trim();
    if bersih.is_empty() {
        return Err(GalatCli::Masukan(
            "ID kartu triase tidak boleh kosong".to_owned(),
        ));
    }
    Ok(IdKartu(bersih.to_owned()))
}

fn kategori_triase(a: &ArgTriase) -> Result<KategoriTriase, GalatCli> {
    if let Some(k) = a.kategori {
        return Ok(k.into());
    }
    // Observasi yang tidak dibaca pada cabang START yang dilalui tidak diwajibkan:
    // korban berjalan dan korban tanpa napas spontan diputuskan sebelum laju napas,
    // sedangkan laju napas di atas batas atau nadi radial tak teraba memutuskan
    // sebelum waktu pengisian kapiler.
    let berhenti_sebelum_laju = a.dapat_berjalan || a.tidak_bernapas;
    let laju = match a.laju_napas {
        Some(laju) => laju,
        None if berhenti_sebelum_laju => 0,
        None => {
            return Err(GalatCli::Masukan(
                "--start membutuhkan --laju-napas untuk korban yang tidak berjalan dan bernapas"
                    .to_owned(),
            ));
        }
    };
    let berhenti_sebelum_kapiler =
        berhenti_sebelum_laju || laju > BATAS_LAJU_NAPAS || a.tanpa_nadi_radial;
    let kapiler = match a.kapiler_ds {
        Some(kapiler) => kapiler,
        None if berhenti_sebelum_kapiler => 0,
        None => {
            return Err(GalatCli::Masukan(
                "--start membutuhkan --kapiler-ds bila laju napas tidak melebihi 30 per menit \
                 dan nadi radial teraba"
                    .to_owned(),
            ));
        }
    };
    Ok(klasifikasi_start(&ObservasiStart {
        dapat_berjalan: a.dapat_berjalan,
        bernapas_spontan: !a.tidak_bernapas,
        bernapas_setelah_jalan_napas_dibuka: a.bernapas_setelah_jalan_napas_dibuka,
        laju_napas_per_menit: laju,
        nadi_radial_teraba: !a.tanpa_nadi_radial,
        pengisian_kapiler_ds: kapiler,
        mengikuti_perintah_sederhana: !a.tidak_mengikuti_perintah,
    }))
}

fn operasi(perintah: &Perintah) -> Result<Option<Operasi>, GalatCli> {
    let op = match perintah {
        Perintah::Triase(a) => Operasi::NilaiTriase {
            id: id_kartu(&a.id)?,
            kategori: kategori_triase(a)?,
        },
        Perintah::Status { id, status } => Operasi::UbahStatus {
            id: id_kartu(id)?,
            status: (*status).into(),
        },
        Perintah::Lokasi { id, kode_wilayah } => Operasi::AturLokasi {
            id: id_kartu(id)?,
            lokasi: KodeWilayah(kode_wilayah.trim().to_owned()),
        },
        Perintah::Penanda { id, penanda, hapus } => {
            let id = id_kartu(id)?;
            let penanda = (*penanda).into();
            if *hapus {
                Operasi::HapusPenanda { id, penanda }
            } else {
                Operasi::TambahPenanda { id, penanda }
            }
        }
        Perintah::Stok(a) => {
            let kunci = KunciStok {
                posko: a.posko.clone(),
                barang: a.barang.clone(),
            };
            match (a.masuk, a.keluar) {
                (Some(jumlah), None) => Operasi::StokMasuk { kunci, jumlah },
                (None, Some(jumlah)) => Operasi::StokKeluar { kunci, jumlah },
                _ => {
                    return Err(GalatCli::Masukan(
                        "pilih salah satu: --masuk atau --keluar".to_owned(),
                    ));
                }
            }
        }
        Perintah::Permintaan {
            posko,
            barang,
            jumlah,
            tutup,
        } => {
            let p = Permintaan {
                posko: posko.clone(),
                barang: barang.clone(),
                jumlah: *jumlah,
            };
            if *tutup {
                Operasi::TutupPermintaan(p)
            } else {
                Operasi::AjukanPermintaan(p)
            }
        }
        _ => return Ok(None),
    };
    Ok(Some(op))
}

fn ringkas_operasi(op: &Operasi, r: &Replika) -> String {
    match op {
        Operasi::NilaiTriase { id, kategori } => {
            let mut pesan = format!("Korban {} dicatat sebagai {}.", id.0, kategori.kode());
            if r.state.korban.get(id).is_some_and(|k| k.konflik_triase()) {
                pesan.push_str(
                    " Peringatan: terdapat penilaian lain yang berbeda; lakukan triase ulang.",
                );
            }
            pesan
        }
        Operasi::StokKeluar { kunci, .. } | Operasi::StokMasuk { kunci, .. } => {
            let nilai = r.state.stok(kunci);
            let mut pesan = format!("Stok {} di {}: {nilai}.", kunci.barang, kunci.posko);
            if nilai < 0 {
                pesan.push_str(" Peringatan: stok tercatat negatif (defisit).");
            }
            pesan
        }
        _ => "Perubahan dicatat.".to_owned(),
    }
}

fn json<T: serde::Serialize>(nilai: &T) -> Result<String, GalatCli> {
    serde_json::to_string_pretty(nilai).map_err(|e| GalatCli::Data(e.to_string()))
}

/// Menjalankan satu perintah dan mengembalikan teks keluaran untuk dicetak.
///
/// # Errors
/// Galat berkas, data rusak, atau masukan tidak valid.
pub fn jalankan(cli: &Cli, sekarang_ms: u64) -> Result<String, GalatCli> {
    let berkas = cli.berkas.as_path();
    if let Perintah::Init { replika } = cli.perintah {
        if berkas.exists() {
            return Err(GalatCli::BerkasSudahAda(berkas.to_owned()));
        }
        simpan_replika(berkas, &Replika::baru(ReplikaId(replika)))?;
        return Ok(format!("Replika {replika} dibuat di {}.", berkas.display()));
    }
    let mut r = muat_replika(berkas)?;
    if let Some(op) = operasi(&cli.perintah)? {
        r.catat(&op, sekarang_ms);
        simpan_replika(berkas, &r)?;
        return Ok(ringkas_operasi(&op, &r));
    }
    match &cli.perintah {
        Perintah::RingkasanSinkron { keluar } => {
            tulis_atomik(
                keluar,
                &ringkasan_ke_bait(&r.ringkasan()).map_err(|e| GalatCli::Data(e.0))?,
            )?;
            Ok(format!(
                "Ringkasan sinkron ditulis ke {}.",
                keluar.display()
            ))
        }
        Perintah::Ekspor {
            ringkasan_peer,
            kapasitas,
            keluar,
        } => {
            if *kapasitas == 0 {
                return Err(GalatCli::Masukan("kapasitas minimal 1 bundle".to_owned()));
            }
            let peer = ringkasan_dari_bait(&baca_terbatas(ringkasan_peer, BATAS_UKURAN_RINGKASAN)?)
                .map_err(|e| GalatCli::Data(e.0))?;
            let paket = siapkan_paket(
                &r,
                &peer,
                *kapasitas,
                sekarang_ms,
                &KebijakanPrioritas::default(),
            )
            .map_err(|e| GalatCli::Data(e.to_string()))?;
            tulis_atomik(keluar, &paket.bait)?;
            let [p0, p1, p2] = paket.rincian.per_prioritas;
            Ok(format!(
                "Paket ditulis ke {}: P0 {p0}, P1 {p1}, P2 {p2}; {} delta tidak dimuat.",
                keluar.display(),
                paket.rincian.ditinggal
            ))
        }
        Perintah::Impor { paket } => {
            let hasil = terapkan_paket(
                &mut r,
                &baca_terbatas(paket, BATAS_UKURAN_PAKET)?,
                sekarang_ms,
            )
            .map_err(|e| GalatCli::Data(e.to_string()))?;
            simpan_replika(berkas, &r)?;
            let mut pesan = format!(
                "Paket diterapkan: {} baru, {} sudah dimiliki, {} ditolak.",
                hasil.diterima,
                hasil.duplikat,
                hasil.ditolak.len()
            );
            for alasan in &hasil.ditolak {
                pesan.push_str("\n- ");
                pesan.push_str(alasan);
            }
            Ok(pesan)
        }
        Perintah::Laporan { format } => match format {
            FormatLaporan::Json => json(&ringkas(&r.state)),
            FormatLaporan::KorbanJson => json(&daftar_korban(&r.state)),
            FormatLaporan::Csv => Ok(korban_csv(&r.state)),
        },
        _ => Err(GalatCli::Masukan("perintah tidak dikenali".to_owned())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn arg_start() -> ArgTriase {
        ArgTriase {
            id: "CJ-0001".into(),
            kategori: None,
            start: true,
            dapat_berjalan: false,
            tidak_bernapas: false,
            bernapas_setelah_jalan_napas_dibuka: false,
            laju_napas: Some(24),
            tanpa_nadi_radial: false,
            kapiler_ds: Some(15),
            tidak_mengikuti_perintah: false,
        }
    }

    fn galat(argumen: &[&str]) -> String {
        match urai_argumen(argumen.iter().copied()) {
            Ok(_) => String::new(),
            Err(e) => pesan_galat_argumen(&e).unwrap_or_default(),
        }
    }

    #[test]
    fn galat_argumen_berbahasa_indonesia() {
        let p = galat(&["triage", "triase", "CJ-1", "--kategori", "UNGU"]);
        assert!(
            p.starts_with("nilai 'UNGU' tidak valid untuk --kategori"),
            "{p}"
        );
        assert!(p.contains("pilihan: MERAH, KUNING, HIJAU, HITAM"), "{p}");
        assert!(galat(&["triage", "ekspor"]).starts_with("argumen wajib belum diisi"));
        assert!(galat(&["triage", "terbang"]).starts_with("perintah 'terbang' tidak dikenal"));
        assert!(galat(&["triage", "status", "--paksa"]).starts_with("argumen '--paksa'"));
        assert!(galat(&["triage"]).starts_with("perintah belum diberikan"));
        let bentrok = galat(&["triage", "triase", "CJ-1", "--kategori", "MERAH", "--start"]);
        assert!(bentrok.contains("tidak dapat dipakai bersama"), "{bentrok}");
        assert!(galat(&["triage", "stok", "P", "B", "--masuk", "x"]).starts_with("nilai 'x'"));
    }

    #[test]
    fn baris_penggunaan_tanpa_token_inggris() {
        for argumen in [
            vec!["triage", "--help"],
            vec!["triage", "triase", "--help"],
            vec!["triage", "ekspor", "--help"],
        ] {
            let teks = urai_argumen(argumen)
                .err()
                .map(|e| e.render().to_string())
                .unwrap_or_default();
            assert!(teks.contains("[OPSI]"), "{teks}");
            assert!(
                !teks.contains("OPTIONS") && !teks.contains("Usage"),
                "{teks}"
            );
        }
    }

    #[test]
    fn berkas_peer_melebihi_batas_ditolak_tanpa_dibaca_penuh() {
        let folder = std::env::temp_dir().join(format!("triage-cli-batas-{}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        let berkas = folder.join("paket.paket");
        tulis_atomik(&berkas, &[7_u8; 11]).unwrap();
        assert_eq!(baca_terbatas(&berkas, 11).unwrap().len(), 11);
        let galat = baca_terbatas(&berkas, 10).unwrap_err().to_string();
        assert!(galat.contains("melebihi batas ukuran 10 bait"), "{galat}");
        assert!(!folder.join("paket.paket.sementara").exists());
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn bantuan_dan_versi_tetap_dicetak_clap() {
        for argumen in [["triage", "--help"], ["triage", "-V"]] {
            let e = urai_argumen(argumen).err();
            assert!(e.as_ref().is_some_and(|e| pesan_galat_argumen(e).is_none()));
        }
    }

    #[test]
    fn start_dari_bendera_cli() {
        assert_eq!(
            kategori_triase(&arg_start()).ok(),
            Some(KategoriTriase::Kuning)
        );
        let a = ArgTriase {
            tanpa_nadi_radial: true,
            ..arg_start()
        };
        assert_eq!(kategori_triase(&a).ok(), Some(KategoriTriase::Merah));
        let a = ArgTriase {
            laju_napas: None,
            ..arg_start()
        };
        assert!(kategori_triase(&a).is_err());
    }

    #[test]
    fn start_hanya_mewajibkan_observasi_pada_cabang_yang_dilalui() {
        let tanpa_ukuran = ArgTriase {
            laju_napas: None,
            kapiler_ds: None,
            ..arg_start()
        };
        let berjalan = ArgTriase {
            dapat_berjalan: true,
            ..tanpa_ukuran.clone()
        };
        assert_eq!(kategori_triase(&berjalan).ok(), Some(KategoriTriase::Hijau));
        let apnea = ArgTriase {
            tidak_bernapas: true,
            ..tanpa_ukuran.clone()
        };
        assert_eq!(kategori_triase(&apnea).ok(), Some(KategoriTriase::Hitam));
        let napas_cepat = ArgTriase {
            laju_napas: Some(34),
            ..tanpa_ukuran.clone()
        };
        assert_eq!(
            kategori_triase(&napas_cepat).ok(),
            Some(KategoriTriase::Merah)
        );
        let tanpa_nadi = ArgTriase {
            laju_napas: Some(20),
            tanpa_nadi_radial: true,
            ..tanpa_ukuran.clone()
        };
        assert_eq!(
            kategori_triase(&tanpa_nadi).ok(),
            Some(KategoriTriase::Merah)
        );
        let perlu_kapiler = ArgTriase {
            laju_napas: Some(20),
            ..tanpa_ukuran
        };
        assert!(kategori_triase(&perlu_kapiler).is_err());
    }

    #[test]
    fn id_kosong_ditolak() {
        assert!(id_kartu("  ").is_err());
        assert_eq!(id_kartu(" CJ-1 ").ok(), Some(IdKartu("CJ-1".into())));
    }

    #[test]
    fn bantuan_memakai_judul_berbahasa_indonesia() {
        let e = urai_argumen(["triage", "--help"]).expect_err("bantuan");
        let teks = e.to_string();
        assert!(teks.contains("Penggunaan:"));
        assert!(teks.contains("Perintah"));
        assert!(!teks.contains("Print this message"));
        let e = urai_argumen(["triage", "impor", "--help"]).expect_err("bantuan");
        assert!(e.to_string().contains("Menerapkan paket"));
        let cli = urai_argumen(["triage", "--berkas", "x.tao", "laporan"]).expect("valid");
        assert_eq!(cli.berkas, PathBuf::from("x.tao"));
    }

    #[test]
    fn galat_berbahasa_indonesia() {
        let e = GalatCli::BerkasSudahAda(PathBuf::from("a.tao"));
        assert!(e.to_string().contains("sudah ada"));
        assert!(
            GalatCli::Masukan("x".into())
                .to_string()
                .starts_with("masukan")
        );
    }
}

import { type Hasil, berhasil, gagal } from "./hasil.js";

/** Observasi lapangan untuk algoritme START (Benson dkk., 1996). */
export interface ObservasiStart {
  readonly dapat_berjalan: boolean;
  readonly bernapas_spontan: boolean;
  readonly bernapas_setelah_jalan_napas_dibuka: boolean;
  readonly laju_napas_per_menit: number;
  readonly nadi_radial_teraba: boolean;
  readonly pengisian_kapiler_ds: number;
  readonly mengikuti_perintah_sederhana: boolean;
}

export interface IsianStart {
  readonly dapatBerjalan: boolean;
  readonly bernapasSpontan: boolean;
  readonly bernapasSetelahJalanNapasDibuka: boolean;
  readonly lajuNapas: string;
  readonly nadiRadialTeraba: boolean;
  /** Waktu pengisian kapiler dalam detik, boleh desimal satu angka. */
  readonly pengisianKapilerDetik: string;
  readonly mengikutiPerintah: boolean;
}

const BATAS_U16 = 65_535;
/** Batas laju napas START; nilainya sama dengan BATAS_LAJU_NAPAS di triage-core. */
export const BATAS_LAJU_NAPAS = 30;

/**
 * Mengubah isian formulir menjadi observasi yang dapat dikirim ke inti.
 *
 * Laju napas hanya wajib bila korban tidak berjalan dan bernapas spontan; waktu
 * pengisian kapiler hanya wajib bila laju napas tidak melebihi batas dan nadi radial
 * teraba. Isian yang tidak dibaca pada cabang START yang dilalui diisi 0.
 */
export function observasiDariIsian(isian: IsianStart): Hasil<ObservasiStart> {
  const berhentiSebelumLaju = isian.dapatBerjalan || !isian.bernapasSpontan;
  const teksLaju = isian.lajuNapas.trim();
  let laju = 0;
  if (teksLaju !== "" || !berhentiSebelumLaju) {
    laju = Number(teksLaju);
    if (teksLaju === "" || !Number.isInteger(laju) || laju < 0 || laju > 120) {
      return gagal("laju napas harus bilangan bulat 0 sampai 120 per menit");
    }
  }
  const berhentiSebelumKapiler =
    berhentiSebelumLaju || laju > BATAS_LAJU_NAPAS || !isian.nadiRadialTeraba;
  const teksKapiler = isian.pengisianKapilerDetik.trim().replace(",", ".");
  let detik = 0;
  if (teksKapiler !== "" || !berhentiSebelumKapiler) {
    detik = Number(teksKapiler);
    if (teksKapiler === "" || !Number.isFinite(detik) || detik < 0 || detik > 60) {
      return gagal("waktu pengisian kapiler harus 0 sampai 60 detik");
    }
  }
  const desidetik = Math.round(detik * 10);
  return berhasil({
    dapat_berjalan: isian.dapatBerjalan,
    bernapas_spontan: isian.bernapasSpontan,
    bernapas_setelah_jalan_napas_dibuka: isian.bernapasSetelahJalanNapasDibuka,
    laju_napas_per_menit: Math.min(laju, BATAS_U16),
    nadi_radial_teraba: isian.nadiRadialTeraba,
    pengisian_kapiler_ds: Math.min(desidetik, BATAS_U16),
    mengikuti_perintah_sederhana: isian.mengikutiPerintah,
  });
}

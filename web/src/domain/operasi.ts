import { type Hasil, berhasil, gagal } from "./hasil.js";
import type { Kategori, Penanda, Status } from "./triase.js";

/** Bentuk JSON operasi yang diterima `triage-core` (enum bertag eksternal). */
export type Operasi =
  | { readonly NilaiTriase: { readonly id: string; readonly kategori: Kategori } }
  | { readonly UbahStatus: { readonly id: string; readonly status: Status } }
  | { readonly AturLokasi: { readonly id: string; readonly lokasi: string } }
  | { readonly AturNama: { readonly id: string; readonly nama: string } }
  | { readonly AturCatatan: { readonly id: string; readonly catatan: string } }
  | { readonly TambahPenanda: { readonly id: string; readonly penanda: Penanda } }
  | { readonly HapusPenanda: { readonly id: string; readonly penanda: Penanda } }
  | { readonly StokMasuk: { readonly kunci: KunciStok; readonly jumlah: number } }
  | { readonly StokKeluar: { readonly kunci: KunciStok; readonly jumlah: number } }
  | { readonly AjukanPermintaan: Permintaan }
  | { readonly TutupPermintaan: Permintaan };

export interface KunciStok {
  readonly posko: string;
  readonly barang: string;
}

export interface Permintaan extends KunciStok {
  readonly jumlah: number;
}

const PANJANG_MAKS = 120;

/** ID kartu triase: dipangkas, tidak kosong, tanpa karakter kendali. */
export function idKartu(masukan: string): Hasil<string> {
  const id = masukan.trim();
  if (id.length === 0) return gagal("ID kartu triase tidak boleh kosong");
  if (id.length > PANJANG_MAKS) return gagal(`ID kartu triase maksimal ${PANJANG_MAKS} karakter`);
  if (/\p{Cc}/u.test(id)) return gagal("ID kartu triase memuat karakter kendali");
  return berhasil(id);
}

/** Kode posko atau barang: huruf besar, angka, garis bawah, dan tanda hubung. */
export function kode(masukan: string, nama: string): Hasil<string> {
  const k = masukan.trim().toUpperCase();
  if (!/^[A-Z0-9][A-Z0-9_-]{0,63}$/.test(k)) {
    return gagal(`${nama} harus berupa huruf, angka, _ atau -, maksimal 64 karakter`);
  }
  return berhasil(k);
}

/** Jumlah barang: bilangan bulat 0 sampai 2^53 − 1. */
export function jumlah(masukan: number): Hasil<number> {
  if (!Number.isSafeInteger(masukan) || masukan < 0) {
    return gagal("jumlah harus bilangan bulat tidak negatif");
  }
  return berhasil(masukan);
}

export function nilaiTriase(id: string, kategori: Kategori): Hasil<Operasi> {
  const i = idKartu(id);
  return i.ok ? berhasil({ NilaiTriase: { id: i.nilai, kategori } }) : gagal(i.galat);
}

export function ubahStatus(id: string, status: Status): Hasil<Operasi> {
  const i = idKartu(id);
  return i.ok ? berhasil({ UbahStatus: { id: i.nilai, status } }) : gagal(i.galat);
}

export function aturLokasi(id: string, kodeWilayah: string): Hasil<Operasi> {
  const i = idKartu(id);
  if (!i.ok) return gagal(i.galat);
  const w = kodeWilayah.trim();
  if (!/^\d{2}(\.\d{2}){0,2}(\.\d{4})?$/.test(w)) {
    return gagal("kode wilayah harus berformat 32, 32.03, 32.03.21, atau 32.03.21.2001");
  }
  return berhasil({ AturLokasi: { id: i.nilai, lokasi: w } });
}

export function penanda(id: string, p: Penanda, hapus: boolean): Hasil<Operasi> {
  const i = idKartu(id);
  if (!i.ok) return gagal(i.galat);
  return berhasil(hapus ? { HapusPenanda: { id: i.nilai, penanda: p } } : { TambahPenanda: { id: i.nilai, penanda: p } });
}

function kunciDanJumlah(posko: string, barang: string, n: number): Hasil<{ kunci: KunciStok; jumlah: number }> {
  const p = kode(posko, "kode posko");
  if (!p.ok) return gagal(p.galat);
  const b = kode(barang, "kode barang");
  if (!b.ok) return gagal(b.galat);
  const j = jumlah(n);
  if (!j.ok) return gagal(j.galat);
  return berhasil({ kunci: { posko: p.nilai, barang: b.nilai }, jumlah: j.nilai });
}

export function stok(posko: string, barang: string, n: number, arah: "masuk" | "keluar"): Hasil<Operasi> {
  const h = kunciDanJumlah(posko, barang, n);
  if (!h.ok) return gagal(h.galat);
  return berhasil(arah === "masuk" ? { StokMasuk: h.nilai } : { StokKeluar: h.nilai });
}

export function permintaan(posko: string, barang: string, n: number, tutup: boolean): Hasil<Operasi> {
  const h = kunciDanJumlah(posko, barang, n);
  if (!h.ok) return gagal(h.galat);
  const isi: Permintaan = { ...h.nilai.kunci, jumlah: h.nilai.jumlah };
  return berhasil(tutup ? { TutupPermintaan: isi } : { AjukanPermintaan: isi });
}

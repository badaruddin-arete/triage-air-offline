import { type Hasil, berhasil, gagal } from "./hasil.js";
import {
  KATEGORI,
  LABEL_PENANDA,
  LABEL_STATUS,
  PENANDA,
  STATUS,
  type Kategori,
  adalahKategori,
  peringkat,
} from "./triase.js";

export interface Defisit {
  readonly kunci: { readonly posko: string; readonly barang: string };
  readonly nilai: number;
}

export interface RingkasanPengkajian {
  readonly total_korban: number;
  readonly per_kategori: Readonly<Record<string, number>>;
  readonly konflik_triase: number;
  readonly per_status: Readonly<Record<string, number>>;
  readonly per_wilayah: Readonly<Record<string, number>>;
  readonly kelompok_rentan: Readonly<Record<string, number>>;
  readonly defisit: readonly Defisit[];
  readonly permintaan_terbuka: number;
}

export interface BarisKorban {
  readonly id_kartu: string;
  readonly kategori_sementara: Kategori | null;
  readonly penilaian: readonly Kategori[];
  readonly konflik: boolean;
  readonly status: string | null;
  readonly kode_wilayah: string | null;
  readonly nama: string | null;
  readonly catatan: string | null;
  readonly kelompok_rentan: readonly string[];
}

export interface HasilImpor {
  readonly diterima: number;
  readonly duplikat: number;
  readonly ditolak: readonly string[];
}

export interface RincianPaket {
  readonly per_prioritas: readonly [number, number, number];
  readonly ditinggal: number;
}

type Objek = Readonly<Record<string, unknown>>;

const objek = (x: unknown): x is Objek => typeof x === "object" && x !== null && !Array.isArray(x);
const bulat = (x: unknown): x is number => Number.isSafeInteger(x) && (x as number) >= 0;
const teksAtauNull = (x: unknown): x is string | null => x === null || typeof x === "string";

function petaHitung(x: unknown): x is Record<string, number> {
  return objek(x) && Object.values(x).every(bulat);
}

function parse(json: string): Hasil<unknown> {
  try {
    return berhasil(JSON.parse(json) as unknown);
  } catch {
    return gagal("keluaran inti bukan JSON yang valid");
  }
}

export function bacaRingkasan(json: string): Hasil<RingkasanPengkajian> {
  const p = parse(json);
  if (!p.ok) return p;
  const x = p.nilai;
  if (
    !objek(x) ||
    !bulat(x["total_korban"]) ||
    !bulat(x["konflik_triase"]) ||
    !bulat(x["permintaan_terbuka"]) ||
    !petaHitung(x["per_kategori"]) ||
    !petaHitung(x["per_status"]) ||
    !petaHitung(x["per_wilayah"]) ||
    !petaHitung(x["kelompok_rentan"]) ||
    !Array.isArray(x["defisit"])
  ) {
    return gagal("ringkasan pengkajian tidak sesuai skema");
  }
  const defisit = x["defisit"] as unknown[];
  const defisitValid = defisit.every(
    (d) =>
      objek(d) &&
      objek(d["kunci"]) &&
      typeof d["kunci"]["posko"] === "string" &&
      typeof d["kunci"]["barang"] === "string" &&
      Number.isSafeInteger(d["nilai"]) &&
      (d["nilai"] as number) < 0,
  );
  if (!defisitValid) return gagal("data defisit tidak sesuai skema");
  return berhasil(x as unknown as RingkasanPengkajian);
}

export function bacaDaftarKorban(json: string): Hasil<readonly BarisKorban[]> {
  const p = parse(json);
  if (!p.ok) return p;
  if (!Array.isArray(p.nilai)) return gagal("daftar korban harus berupa larik");
  for (const b of p.nilai as unknown[]) {
    const valid =
      objek(b) &&
      typeof b["id_kartu"] === "string" &&
      (b["kategori_sementara"] === null || adalahKategori(b["kategori_sementara"])) &&
      Array.isArray(b["penilaian"]) &&
      (b["penilaian"] as unknown[]).every(adalahKategori) &&
      typeof b["konflik"] === "boolean" &&
      teksAtauNull(b["status"]) &&
      teksAtauNull(b["kode_wilayah"]) &&
      teksAtauNull(b["nama"]) &&
      teksAtauNull(b["catatan"]) &&
      Array.isArray(b["kelompok_rentan"]);
    if (!valid) return gagal("baris korban tidak sesuai skema");
  }
  return berhasil(p.nilai as BarisKorban[]);
}

export function bacaHasilImpor(json: string): Hasil<HasilImpor> {
  const p = parse(json);
  if (!p.ok) return p;
  const x = p.nilai;
  if (
    !objek(x) ||
    !bulat(x["diterima"]) ||
    !bulat(x["duplikat"]) ||
    !Array.isArray(x["ditolak"]) ||
    !(x["ditolak"] as unknown[]).every((d) => typeof d === "string")
  ) {
    return gagal("hasil impor tidak sesuai skema");
  }
  return berhasil(x as unknown as HasilImpor);
}

export function bacaRincianPaket(json: string): Hasil<RincianPaket> {
  const p = parse(json);
  if (!p.ok) return p;
  const x = p.nilai;
  const pp = objek(x) ? x["per_prioritas"] : undefined;
  if (!objek(x) || !Array.isArray(pp) || pp.length !== 3 || !pp.every(bulat) || !bulat(x["ditinggal"])) {
    return gagal("rincian paket tidak sesuai skema");
  }
  return berhasil(x as unknown as RincianPaket);
}

/** Mengurutkan korban: prioritas penanganan, konflik lebih dulu, lalu ID kartu. */
export function urutkanKorban(daftar: readonly BarisKorban[]): BarisKorban[] {
  return [...daftar].sort(
    (a, b) =>
      peringkat(a.kategori_sementara) - peringkat(b.kategori_sementara) ||
      Number(b.konflik) - Number(a.konflik) ||
      (a.id_kartu < b.id_kartu ? -1 : a.id_kartu > b.id_kartu ? 1 : 0),
  );
}

/** Baris teks ringkasan untuk ditampilkan atau dibacakan melalui radio. */
export function barisRingkasan(r: RingkasanPengkajian): string[] {
  const baris = [`Total korban tercatat: ${r.total_korban}`];
  for (const k of KATEGORI) baris.push(`${k}: ${r.per_kategori[k] ?? 0}`);
  const belum = r.per_kategori["BELUM_DINILAI"] ?? 0;
  if (belum > 0) baris.push(`Belum dinilai: ${belum}`);
  if (r.konflik_triase > 0) baris.push(`Perlu triase ulang (penilaian berbeda): ${r.konflik_triase}`);
  for (const s of STATUS) {
    const n = r.per_status[s] ?? 0;
    if (n > 0) baris.push(`${LABEL_STATUS[s]}: ${n}`);
  }
  for (const p of PENANDA) {
    const n = r.kelompok_rentan[p] ?? 0;
    if (n > 0) baris.push(`Kelompok rentan, ${LABEL_PENANDA[p].toLowerCase()}: ${n}`);
  }
  for (const d of r.defisit) baris.push(`Defisit ${d.kunci.barang} di ${d.kunci.posko}: ${d.nilai}`);
  baris.push(`Permintaan logistik terbuka: ${r.permintaan_terbuka}`);
  return baris;
}

export function teksHasilImpor(h: HasilImpor): string {
  const pokok = `${h.diterima} perubahan baru, ${h.duplikat} sudah dimiliki, ${h.ditolak.length} ditolak.`;
  return h.ditolak.length === 0 ? pokok : `${pokok} Alasan: ${h.ditolak.join("; ")}`;
}

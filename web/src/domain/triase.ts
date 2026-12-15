/** Empat kelas triase START, terurut menurut prioritas penanganan. */
export const KATEGORI = ["MERAH", "KUNING", "HIJAU", "HITAM"] as const;
export type Kategori = (typeof KATEGORI)[number];

export const STATUS = ["DITEMUKAN", "DIEVAKUASI", "DIRAWAT", "DIRUJUK"] as const;
export type Status = (typeof STATUS)[number];

/** Kelompok rentan menurut Pasal 55 ayat (2) UU 24/2007. */
export const PENANDA = ["BAYI_BALITA_ANAK", "HAMIL_MENYUSUI", "DISABILITAS", "LANJUT_USIA"] as const;
export type Penanda = (typeof PENANDA)[number];

export interface Tampilan {
  readonly label: string;
  readonly latar: string;
  readonly teks: string;
}

export const TAMPILAN_KATEGORI: Readonly<Record<Kategori, Tampilan>> = {
  MERAH: { label: "Merah: segera", latar: "#B71C1C", teks: "#FFFFFF" },
  KUNING: { label: "Kuning: dapat ditunda", latar: "#F9A825", teks: "#1A1A1A" },
  HIJAU: { label: "Hijau: ringan", latar: "#1B5E20", teks: "#FFFFFF" },
  HITAM: { label: "Hitam: harapan hidup kecil atau meninggal", latar: "#212121", teks: "#FFFFFF" },
};

export const TAMPILAN_BELUM_DINILAI: Tampilan = { label: "Belum dinilai", latar: "#ECEFF1", teks: "#263238" };

export const LABEL_STATUS: Readonly<Record<Status, string>> = {
  DITEMUKAN: "Ditemukan",
  DIEVAKUASI: "Dievakuasi",
  DIRAWAT: "Dirawat",
  DIRUJUK: "Dirujuk",
};

export const LABEL_PENANDA: Readonly<Record<Penanda, string>> = {
  BAYI_BALITA_ANAK: "Bayi, balita, atau anak",
  HAMIL_MENYUSUI: "Hamil atau menyusui",
  DISABILITAS: "Penyandang disabilitas",
  LANJUT_USIA: "Lanjut usia",
};

export const adalahKategori = (x: unknown): x is Kategori =>
  typeof x === "string" && (KATEGORI as readonly string[]).includes(x);
export const adalahStatus = (x: unknown): x is Status =>
  typeof x === "string" && (STATUS as readonly string[]).includes(x);
export const adalahPenanda = (x: unknown): x is Penanda =>
  typeof x === "string" && (PENANDA as readonly string[]).includes(x);

export function tampilanKategori(k: Kategori | null): Tampilan {
  return k === null ? TAMPILAN_BELUM_DINILAI : TAMPILAN_KATEGORI[k];
}

/** Indeks prioritas: 0 untuk MERAH, 4 untuk korban yang belum dinilai. */
export function peringkat(k: Kategori | null): number {
  return k === null ? KATEGORI.length : KATEGORI.indexOf(k);
}

function luminansi(hex: string): number {
  const kanal = [1, 3, 5].map((i) => Number.parseInt(hex.slice(i, i + 2), 16) / 255);
  const [r, g, b] = kanal.map((c) => (c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4)) as [
    number,
    number,
    number,
  ];
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

/** Rasio kontras WCAG 2.x antara dua warna `#RRGGBB`. */
export function rasioKontras(a: string, b: string): number {
  if (!/^#[0-9A-Fa-f]{6}$/.test(a) || !/^#[0-9A-Fa-f]{6}$/.test(b)) {
    throw new RangeError(`warna harus berformat #RRGGBB: ${a}, ${b}`);
  }
  const [terang, gelap] = [luminansi(a), luminansi(b)].sort((x, y) => y - x) as [number, number];
  return (terang + 0.05) / (gelap + 0.05);
}

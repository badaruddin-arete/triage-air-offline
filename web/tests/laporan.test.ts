import { describe, expect, it } from "vitest";
import fc from "fast-check";
import {
  type BarisKorban,
  barisRingkasan,
  bacaDaftarKorban,
  bacaHasilImpor,
  bacaRincianPaket,
  bacaRingkasan,
  teksHasilImpor,
  urutkanKorban,
} from "../src/domain/laporan.js";
import { KATEGORI, type Kategori } from "../src/domain/triase.js";

const ringkasanContoh = {
  total_korban: 6,
  per_kategori: { MERAH: 2, KUNING: 1, HIJAU: 2, BELUM_DINILAI: 1 },
  konflik_triase: 1,
  per_status: { DIEVAKUASI: 3 },
  per_wilayah: { "32.01.10.2003": 3, TANPA_WILAYAH: 3 },
  kelompok_rentan: { HAMIL_MENYUSUI: 1 },
  defisit: [{ kunci: { posko: "POSKO-CIBEBER", barang: "BERAS_KG" }, nilai: -30 }],
  permintaan_terbuka: 8,
};

describe("pembacaan keluaran inti", () => {
  it("ringkasan valid dibaca dan diubah ke baris teks", () => {
    const h = bacaRingkasan(JSON.stringify(ringkasanContoh));
    expect(h.ok).toBe(true);
    if (!h.ok) return;
    expect(barisRingkasan(h.nilai)).toEqual([
      "Total korban tercatat: 6",
      "MERAH: 2",
      "KUNING: 1",
      "HIJAU: 2",
      "HITAM: 0",
      "Belum dinilai: 1",
      "Perlu triase ulang (penilaian berbeda): 1",
      "Dievakuasi: 3",
      "Kelompok rentan, hamil atau menyusui: 1",
      "Defisit BERAS_KG di POSKO-CIBEBER: -30",
      "Permintaan logistik terbuka: 8",
    ]);
  });

  it("ringkasan kosong hanya memuat total, empat kategori, dan permintaan", () => {
    const h = bacaRingkasan(
      JSON.stringify({ ...ringkasanContoh, total_korban: 0, per_kategori: {}, konflik_triase: 0, per_status: {}, kelompok_rentan: {}, defisit: [], permintaan_terbuka: 0 }),
    );
    expect(h.ok && barisRingkasan(h.nilai).length).toBe(6);
  });

  it("JSON rusak atau skema berbeda ditolak dengan pesan", () => {
    expect(bacaRingkasan("{").ok).toBe(false);
    expect(bacaRingkasan(JSON.stringify({ ...ringkasanContoh, total_korban: -1 })).ok).toBe(false);
    expect(bacaRingkasan(JSON.stringify({ ...ringkasanContoh, per_status: { X: "1" } })).ok).toBe(false);
    expect(bacaRingkasan(JSON.stringify({ ...ringkasanContoh, defisit: [{ kunci: { posko: "A", barang: "B" }, nilai: 5 }] })).ok).toBe(false);
    expect(bacaRingkasan("[]").ok).toBe(false);
    expect(bacaDaftarKorban("{}").ok).toBe(false);
    expect(bacaDaftarKorban("x").ok).toBe(false);
    expect(bacaDaftarKorban(JSON.stringify([{ id_kartu: "A", kategori_sementara: "UNGU" }])).ok).toBe(false);
    expect(bacaHasilImpor(JSON.stringify({ diterima: 1, duplikat: 0, ditolak: [1] })).ok).toBe(false);
    expect(bacaHasilImpor("nul").ok).toBe(false);
    expect(bacaRincianPaket(JSON.stringify({ per_prioritas: [1, 2], ditinggal: 0 })).ok).toBe(false);
    expect(bacaRincianPaket("?").ok).toBe(false);
  });

  it("hasil impor dan rincian paket dibaca", () => {
    const h = bacaHasilImpor(JSON.stringify({ diterima: 3, duplikat: 1, ditolak: ["hash BLAKE3 bundle tidak cocok; bundle rusak"] }));
    expect(h.ok && teksHasilImpor(h.nilai)).toBe(
      "3 perubahan baru, 1 sudah dimiliki, 1 ditolak. Alasan: hash BLAKE3 bundle tidak cocok; bundle rusak",
    );
    expect(teksHasilImpor({ diterima: 0, duplikat: 2, ditolak: [] })).toBe("0 perubahan baru, 2 sudah dimiliki, 0 ditolak.");
    expect(bacaRincianPaket(JSON.stringify({ per_prioritas: [1, 2, 3], ditinggal: 4 })).ok).toBe(true);
  });
});

const arbBaris: fc.Arbitrary<BarisKorban> = fc.record({
  id_kartu: fc.stringMatching(/^[A-Z]{2}-\d{4}$/),
  kategori_sementara: fc.option(fc.constantFrom<Kategori>(...KATEGORI), { nil: null }),
  penilaian: fc.constant([]),
  konflik: fc.boolean(),
  status: fc.constant(null),
  kode_wilayah: fc.constant(null),
  nama: fc.constant(null),
  catatan: fc.constant(null),
  kelompok_rentan: fc.constant([]),
});

describe("urutan daftar korban", () => {
  it("properti: urutan stabil terhadap permutasi masukan dan MERAH selalu di depan", () => {
    fc.assert(
      fc.property(fc.uniqueArray(arbBaris, { selector: (b) => b.id_kartu, maxLength: 40 }), fc.integer(), (daftar, benih) => {
        const acak = [...daftar].sort((a, b) => ((a.id_kartu.charCodeAt(3) * benih) % 7) - ((b.id_kartu.charCodeAt(3) * benih) % 7));
        const u1 = urutkanKorban(daftar);
        expect(urutkanKorban(acak)).toEqual(u1);
        const peringkatUrut = u1.map((b) => (b.kategori_sementara === null ? 4 : KATEGORI.indexOf(b.kategori_sementara)));
        expect(peringkatUrut).toEqual([...peringkatUrut].sort((a, b) => a - b));
      }),
    );
  });

  it("dalam kategori yang sama, korban dengan konflik penilaian didahulukan", () => {
    const b = (id: string, konflik: boolean): BarisKorban => ({
      id_kartu: id,
      kategori_sementara: "KUNING",
      penilaian: [],
      konflik,
      status: null,
      kode_wilayah: null,
      nama: null,
      catatan: null,
      kelompok_rentan: [],
    });
    expect(urutkanKorban([b("A-1", false), b("B-1", true), b("A-0", false)]).map((x) => x.id_kartu)).toEqual(["B-1", "A-0", "A-1"]);
  });
});

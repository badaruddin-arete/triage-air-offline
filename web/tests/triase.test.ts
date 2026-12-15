import { describe, expect, it } from "vitest";
import fc from "fast-check";
import {
  KATEGORI,
  TAMPILAN_BELUM_DINILAI,
  TAMPILAN_KATEGORI,
  adalahKategori,
  adalahPenanda,
  adalahStatus,
  peringkat,
  rasioKontras,
  tampilanKategori,
} from "../src/domain/triase.js";

describe("tampilan kategori START", () => {
  it("setiap pasangan warna memenuhi kontras WCAG AA (4,5:1) untuk teks normal", () => {
    for (const t of [...Object.values(TAMPILAN_KATEGORI), TAMPILAN_BELUM_DINILAI]) {
      expect(rasioKontras(t.latar, t.teks)).toBeGreaterThanOrEqual(4.5);
    }
  });

  it("korban belum dinilai memakai tampilan netral dan peringkat terakhir", () => {
    expect(tampilanKategori(null)).toBe(TAMPILAN_BELUM_DINILAI);
    expect(tampilanKategori("MERAH").label).toContain("segera");
    expect(peringkat(null)).toBe(4);
    expect(KATEGORI.map(peringkat)).toEqual([0, 1, 2, 3]);
  });

  it("rasio kontras simetris, minimal 1, dan maksimal 21", () => {
    const hex = fc
      .tuple(fc.integer({ min: 0, max: 255 }), fc.integer({ min: 0, max: 255 }), fc.integer({ min: 0, max: 255 }))
      .map((k) => `#${k.map((c) => c.toString(16).padStart(2, "0")).join("")}`);
    fc.assert(
      fc.property(hex, hex, (a, b) => {
        const r = rasioKontras(a, b);
        expect(r).toBeCloseTo(rasioKontras(b, a), 10);
        expect(r).toBeGreaterThanOrEqual(1);
        expect(r).toBeLessThanOrEqual(21 + 1e-9);
      }),
    );
    expect(rasioKontras("#000000", "#FFFFFF")).toBeCloseTo(21, 5);
    expect(() => rasioKontras("merah", "#FFFFFF")).toThrow(RangeError);
  });

  it("penjaga tipe hanya menerima kode yang dikenal inti", () => {
    expect(adalahKategori("MERAH")).toBe(true);
    expect(adalahKategori("merah")).toBe(false);
    expect(adalahKategori(3)).toBe(false);
    expect(adalahStatus("DIRUJUK")).toBe(true);
    expect(adalahStatus("PULANG")).toBe(false);
    expect(adalahPenanda("LANJUT_USIA")).toBe(true);
    expect(adalahPenanda("LANSIA")).toBe(false);
  });
});

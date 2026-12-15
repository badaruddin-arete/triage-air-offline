import { describe, expect, it } from "vitest";
import fc from "fast-check";
import { type IsianStart, observasiDariIsian } from "../src/domain/observasi.js";

const dasar: IsianStart = {
  dapatBerjalan: false,
  bernapasSpontan: true,
  bernapasSetelahJalanNapasDibuka: false,
  lajuNapas: "24",
  nadiRadialTeraba: true,
  pengisianKapilerDetik: "1,5",
  mengikutiPerintah: true,
};

describe("isian START", () => {
  it("detik pengisian kapiler diubah ke desidetik dan koma desimal diterima", () => {
    const h = observasiDariIsian(dasar);
    expect(h).toEqual({
      ok: true,
      nilai: {
        dapat_berjalan: false,
        bernapas_spontan: true,
        bernapas_setelah_jalan_napas_dibuka: false,
        laju_napas_per_menit: 24,
        nadi_radial_teraba: true,
        pengisian_kapiler_ds: 15,
        mengikuti_perintah_sederhana: true,
      },
    });
  });

  it("isian kosong, pecahan, atau di luar rentang ditolak", () => {
    for (const lajuNapas of ["", "abc", "24.5", "-1", "121"]) {
      expect(observasiDariIsian({ ...dasar, lajuNapas }).ok).toBe(false);
    }
    for (const pengisianKapilerDetik of ["", "x", "-0.1", "61"]) {
      expect(observasiDariIsian({ ...dasar, pengisianKapilerDetik }).ok).toBe(false);
    }
  });

  it("isian yang tidak dibaca pada cabang START yang dilalui boleh kosong", () => {
    const kosong = { ...dasar, lajuNapas: "", pengisianKapilerDetik: "" };
    expect(observasiDariIsian({ ...kosong, dapatBerjalan: true }).ok).toBe(true);
    expect(observasiDariIsian({ ...kosong, bernapasSpontan: false }).ok).toBe(true);
    expect(observasiDariIsian({ ...kosong, lajuNapas: "34" }).ok).toBe(true);
    expect(observasiDariIsian({ ...kosong, lajuNapas: "20", nadiRadialTeraba: false }).ok).toBe(true);
    expect(observasiDariIsian({ ...kosong, lajuNapas: "20" }).ok).toBe(false);
    expect(observasiDariIsian(kosong).ok).toBe(false);
    expect(observasiDariIsian({ ...kosong, dapatBerjalan: true, lajuNapas: "x" }).ok).toBe(false);
  });

  it("properti: setiap laju napas 0..120 diterima tanpa perubahan nilai", () => {
    fc.assert(
      fc.property(fc.integer({ min: 0, max: 120 }), fc.integer({ min: 0, max: 600 }), (laju, ds) => {
        const h = observasiDariIsian({ ...dasar, lajuNapas: String(laju), pengisianKapilerDetik: String(ds / 10) });
        expect(h.ok).toBe(true);
        if (h.ok) {
          expect(h.nilai.laju_napas_per_menit).toBe(laju);
          expect(h.nilai.pengisian_kapiler_ds).toBe(ds);
        }
      }),
    );
  });
});

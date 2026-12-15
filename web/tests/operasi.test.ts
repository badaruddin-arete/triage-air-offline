import { describe, expect, it } from "vitest";
import fc from "fast-check";
import {
  aturLokasi,
  idKartu,
  jumlah,
  kode,
  nilaiTriase,
  penanda,
  permintaan,
  stok,
  ubahStatus,
} from "../src/domain/operasi.js";

describe("validasi masukan operasi", () => {
  it("ID kartu dipangkas dan karakter kendali ditolak", () => {
    expect(idKartu("  CJ-0007 ")).toEqual({ ok: true, nilai: "CJ-0007" });
    expect(idKartu("   ").ok).toBe(false);
    expect(idKartu("CJ\u00000").ok).toBe(false);
    expect(idKartu("X".repeat(121)).ok).toBe(false);
  });

  it("properti: ID hasil validasi tidak pernah kosong dan tidak berspasi di tepi", () => {
    fc.assert(
      fc.property(fc.string(), (s) => {
        const h = idKartu(s);
        if (h.ok) {
          expect(h.nilai.length).toBeGreaterThan(0);
          expect(h.nilai).toBe(h.nilai.trim());
        }
      }),
    );
  });

  it("properti: jumlah hanya menerima bilangan bulat aman tidak negatif", () => {
    fc.assert(
      fc.property(fc.double(), (n) => {
        expect(jumlah(n).ok).toBe(Number.isSafeInteger(n) && n >= 0);
      }),
    );
    fc.assert(
      fc.property(fc.nat(), (n) => {
        expect(jumlah(n)).toEqual({ ok: true, nilai: n });
      }),
    );
  });

  it("kode posko dan barang dinormalisasi ke huruf besar", () => {
    expect(kode(" posko-sukamaju ", "kode posko")).toEqual({ ok: true, nilai: "POSKO-SUKAMAJU" });
    expect(kode("air bersih", "kode barang").ok).toBe(false);
  });

  it("operasi korban berbentuk enum bertag eksternal seperti di triage-core", () => {
    expect(nilaiTriase("CJ-1", "MERAH")).toEqual({ ok: true, nilai: { NilaiTriase: { id: "CJ-1", kategori: "MERAH" } } });
    expect(ubahStatus("CJ-1", "DIRUJUK")).toEqual({ ok: true, nilai: { UbahStatus: { id: "CJ-1", status: "DIRUJUK" } } });
    expect(penanda("CJ-1", "DISABILITAS", false)).toEqual({
      ok: true,
      nilai: { TambahPenanda: { id: "CJ-1", penanda: "DISABILITAS" } },
    });
    expect(penanda("CJ-1", "DISABILITAS", true)).toEqual({
      ok: true,
      nilai: { HapusPenanda: { id: "CJ-1", penanda: "DISABILITAS" } },
    });
    expect(nilaiTriase("", "HIJAU").ok).toBe(false);
    expect(ubahStatus(" ", "DIRAWAT").ok).toBe(false);
    expect(penanda("", "LANJUT_USIA", false).ok).toBe(false);
  });

  it("kode wilayah mengikuti jenjang provinsi sampai desa", () => {
    for (const w of ["32", "32.03", "32.03.21", "32.03.21.2001"]) {
      expect(aturLokasi("CJ-1", w)).toEqual({ ok: true, nilai: { AturLokasi: { id: "CJ-1", lokasi: w } } });
    }
    for (const w of ["3", "32.3", "32.03.21.201", "Cianjur"]) expect(aturLokasi("CJ-1", w).ok).toBe(false);
    expect(aturLokasi("", "32").ok).toBe(false);
  });

  it("operasi logistik menolak jumlah dan kode yang tidak valid", () => {
    expect(stok("posko-a", "air_bersih_l", 20, "keluar")).toEqual({
      ok: true,
      nilai: { StokKeluar: { kunci: { posko: "POSKO-A", barang: "AIR_BERSIH_L" }, jumlah: 20 } },
    });
    expect(stok("posko-a", "air_bersih_l", 20, "masuk").ok).toBe(true);
    expect(permintaan("posko-a", "obat_oralit", 5, true)).toEqual({
      ok: true,
      nilai: { TutupPermintaan: { posko: "POSKO-A", barang: "OBAT_ORALIT", jumlah: 5 } },
    });
    expect(permintaan("posko-a", "obat_oralit", 5, false).ok).toBe(true);
    expect(stok("posko a", "AIR", 1, "masuk").ok).toBe(false);
    expect(stok("A", "air bersih", 1, "masuk").ok).toBe(false);
    expect(stok("A", "AIR", -1, "masuk").ok).toBe(false);
    expect(permintaan("A", "AIR", 1.5, false).ok).toBe(false);
  });
});

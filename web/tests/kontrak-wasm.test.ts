import { describe, expect, it } from "vitest";
import { bacaDaftarKorban, bacaHasilImpor, bacaRincianPaket, bacaRingkasan } from "../src/domain/laporan.js";
import { observasiDariIsian } from "../src/domain/observasi.js";
import { nilaiTriase, penanda, stok } from "../src/domain/operasi.js";
import { MesinTriase } from "../pkg-node/triage_wasm.js";

const T0 = 1_765_771_200_000;

function catat(m: MesinTriase, h: ReturnType<typeof nilaiTriase>, ms: number): void {
  if (!h.ok) throw new Error(h.galat);
  m.catat(JSON.stringify(h.nilai), ms);
}

describe("kontrak JSON antara domain TypeScript dan triage-core (WASM)", () => {
  it("dua perangkat di lokasi longsor bertukar paket dan laporannya sama", () => {
    const posko = new MesinTriase(51);
    const puskesmas = new MesinTriase(52);
    catat(posko, nilaiTriase("LS-0001", "KUNING"), T0);
    catat(puskesmas, nilaiTriase("LS-0001", "MERAH"), T0 + 1_000);
    catat(posko, penanda("LS-0001", "BAYI_BALITA_ANAK", false), T0 + 2_000);
    catat(posko, stok("posko-banaran", "air_bersih_l", 300, "masuk"), T0 + 3_000);
    const obs = observasiDariIsian({
      dapatBerjalan: true,
      bernapasSpontan: true,
      bernapasSetelahJalanNapasDibuka: false,
      lajuNapas: "18",
      nadiRadialTeraba: true,
      pengisianKapilerDetik: "1",
      mengikutiPerintah: true,
    });
    if (!obs.ok) throw new Error(obs.galat);
    expect(posko.nilaiStart("LS-0002", JSON.stringify(obs.nilai), T0 + 4_000)).toBe("HIJAU");

    const paket = posko.siapkanPaket(puskesmas.ringkasanSinkron(), 100, T0 + 5_000);
    const rincian = bacaRincianPaket(paket.rincian());
    expect(rincian.ok && rincian.nilai.per_prioritas).toEqual([2, 2, 0]);
    const impor = bacaHasilImpor(puskesmas.terapkanPaket(paket.bait(), T0 + 6_000));
    expect(impor.ok && impor.nilai).toEqual({ diterima: 4, duplikat: 0, ditolak: [] });
    const balik = puskesmas.siapkanPaket(posko.ringkasanSinkron(), 100, T0 + 7_000);
    posko.terapkanPaket(balik.bait(), T0 + 8_000);

    expect(posko.korbanCsv()).toBe(puskesmas.korbanCsv());
    const r = bacaRingkasan(puskesmas.laporanJson());
    expect(r.ok && r.nilai.konflik_triase).toBe(1);
    expect(r.ok && r.nilai.per_kategori).toEqual({ MERAH: 1, HIJAU: 1 });
    const daftar = bacaDaftarKorban(puskesmas.korbanJson());
    expect(daftar.ok && daftar.nilai.map((b) => [b.id_kartu, b.kategori_sementara, b.konflik])).toEqual([
      ["LS-0001", "MERAH", true],
      ["LS-0002", "HIJAU", false],
    ]);

    const dipulihkan = MesinTriase.muat(puskesmas.simpan());
    expect(dipulihkan.korbanCsv()).toBe(puskesmas.korbanCsv());
  });

  it("waktu bukan bilangan bulat dan operasi asing ditolak oleh inti", () => {
    const m = new MesinTriase(1);
    expect(() => m.catat(JSON.stringify({ NilaiTriase: { id: "A", kategori: "HIJAU" } }), 1.5)).toThrow(/waktu tidak valid/);
    expect(() => m.catat(JSON.stringify({ Hapus: {} }), 1)).toThrow(/operasi tidak dikenali/);
    expect(() => m.terapkanPaket(new Uint8Array([1, 2, 3]), 1)).toThrow();
    expect(bacaRingkasan(m.laporanJson()).ok).toBe(true);
  });
});

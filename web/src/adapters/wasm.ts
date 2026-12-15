import type { MesinPort } from "../domain/port.js";
import init, { MesinTriase } from "../../pkg/triage_wasm.js";

let siap: Promise<unknown> | null = null;

async function pastikanSiap(): Promise<void> {
  siap ??= init({ module_or_path: new URL("../../pkg/triage_wasm_bg.wasm", import.meta.url) });
  await siap;
}

class MesinWasm implements MesinPort {
  constructor(private readonly m: MesinTriase) {}

  get idReplika(): number {
    return this.m.idReplika;
  }
  catat(operasiJson: string, waktuMs: number): void {
    this.m.catat(operasiJson, waktuMs);
  }
  nilaiStart(idKartu: string, observasiJson: string, waktuMs: number): string {
    return this.m.nilaiStart(idKartu, observasiJson, waktuMs);
  }
  ringkasanSinkron(): Uint8Array {
    return this.m.ringkasanSinkron();
  }
  siapkanPaket(ringkasanPeer: Uint8Array, kapasitas: number, waktuMs: number): { bait: Uint8Array; rincianJson: string } {
    const paket = this.m.siapkanPaket(ringkasanPeer, kapasitas, waktuMs);
    try {
      return { bait: paket.bait(), rincianJson: paket.rincian() };
    } finally {
      paket.free();
    }
  }
  terapkanPaket(bait: Uint8Array, waktuMs: number): string {
    return this.m.terapkanPaket(bait, waktuMs);
  }
  laporanJson(): string {
    return this.m.laporanJson();
  }
  korbanJson(): string {
    return this.m.korbanJson();
  }
  korbanCsv(): string {
    return this.m.korbanCsv();
  }
  simpan(): Uint8Array {
    return this.m.simpan();
  }
}

/** Memuat replika tersimpan, atau membuat replika baru dengan nomor yang diberikan. */
export async function bukaMesin(tersimpan: Uint8Array | null, idBaru: () => number): Promise<MesinPort> {
  await pastikanSiap();
  return new MesinWasm(tersimpan === null ? new MesinTriase(idBaru()) : MesinTriase.muat(tersimpan));
}

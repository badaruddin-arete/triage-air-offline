/** Kontrak mesin triase yang dipakai UI; diimplementasikan oleh adapter WASM. */
export interface MesinPort {
  readonly idReplika: number;
  catat(operasiJson: string, waktuMs: number): void;
  nilaiStart(idKartu: string, observasiJson: string, waktuMs: number): string;
  ringkasanSinkron(): Uint8Array;
  siapkanPaket(ringkasanPeer: Uint8Array, kapasitas: number, waktuMs: number): { bait: Uint8Array; rincianJson: string };
  terapkanPaket(bait: Uint8Array, waktuMs: number): string;
  laporanJson(): string;
  korbanJson(): string;
  korbanCsv(): string;
  simpan(): Uint8Array;
}

/** Kontrak penyimpanan lokal berkas replika. */
export interface PenyimpananPort {
  muat(): Promise<Uint8Array | null>;
  simpan(bait: Uint8Array): Promise<void>;
}

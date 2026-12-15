import type { PenyimpananPort } from "../domain/port.js";

const NAMA_DB = "triage-air-offline";
const TOKO = "replika";
const KUNCI = "lokal";

function buka(): Promise<IDBDatabase> {
  return new Promise((selesai, tolak) => {
    const req = indexedDB.open(NAMA_DB, 1);
    req.onupgradeneeded = () => req.result.createObjectStore(TOKO);
    req.onsuccess = () => selesai(req.result);
    req.onerror = () => tolak(req.error ?? new Error("IndexedDB tidak dapat dibuka"));
  });
}

function transaksi<T>(mode: IDBTransactionMode, kerja: (toko: IDBObjectStore) => IDBRequest<T>): Promise<T> {
  return buka().then(
    (db) =>
      new Promise<T>((selesai, tolak) => {
        const tx = db.transaction(TOKO, mode);
        const req = kerja(tx.objectStore(TOKO));
        tx.oncomplete = () => {
          db.close();
          selesai(req.result);
        };
        tx.onerror = () => {
          db.close();
          tolak(tx.error ?? new Error("transaksi IndexedDB gagal"));
        };
      }),
  );
}

/** Penyimpanan replika di IndexedDB peramban; data tidak meninggalkan perangkat. */
export const penyimpananIndexedDb: PenyimpananPort = {
  async muat() {
    const isi: unknown = await transaksi("readonly", (t) => t.get(KUNCI));
    return isi instanceof Uint8Array ? isi : isi instanceof ArrayBuffer ? new Uint8Array(isi) : null;
  },
  async simpan(bait) {
    await transaksi("readwrite", (t) => t.put(bait, KUNCI));
  },
};

/** Nomor replika acak 32-bit dari generator kriptografis peramban. */
export function idReplikaAcak(): number {
  const wadah = new Uint32Array(1);
  crypto.getRandomValues(wadah);
  return wadah[0] ?? 1;
}

import { bukaMesin } from "../adapters/wasm.js";
import { idReplikaAcak, penyimpananIndexedDb } from "../adapters/penyimpanan.js";
import type { Hasil } from "../domain/hasil.js";
import {
  barisRingkasan,
  bacaDaftarKorban,
  bacaHasilImpor,
  bacaRincianPaket,
  bacaRingkasan,
  teksHasilImpor,
  urutkanKorban,
} from "../domain/laporan.js";
import { observasiDariIsian } from "../domain/observasi.js";
import { type Operasi, nilaiTriase, permintaan, stok, ubahStatus } from "../domain/operasi.js";
import type { MesinPort } from "../domain/port.js";
import { adalahKategori, adalahStatus, tampilanKategori, LABEL_STATUS, type Status } from "../domain/triase.js";

const KAPASITAS_KURIR = 500;

function el<T extends HTMLElement>(id: string): T {
  const e = document.getElementById(id);
  if (e === null) throw new Error(`elemen #${id} tidak ditemukan`);
  return e as T;
}

const nilaiInput = (id: string): string => el<HTMLInputElement>(id).value;
const dicentang = (id: string): boolean => el<HTMLInputElement>(id).checked;

function pesan(teks: string, galat = false): void {
  const p = el<HTMLParagraphElement>("pesan");
  p.textContent = teks;
  p.dataset["jenis"] = galat ? "galat" : "info";
}

function unduh(nama: string, isi: Uint8Array | string, jenis: string): void {
  const data = typeof isi === "string" ? isi : new Uint8Array(isi);
  const url = URL.createObjectURL(new Blob([data], { type: jenis }));
  const a = document.createElement("a");
  a.href = url;
  a.download = nama;
  a.click();
  URL.revokeObjectURL(url);
}

async function bacaBerkas(id: string): Promise<Uint8Array | null> {
  const f = el<HTMLInputElement>(id).files?.[0];
  return f === undefined ? null : new Uint8Array(await f.arrayBuffer());
}

function tampilkan(mesin: MesinPort): void {
  const r = bacaRingkasan(mesin.laporanJson());
  const ringkasan = el<HTMLUListElement>("ringkasan");
  ringkasan.replaceChildren(
    ...(r.ok ? barisRingkasan(r.nilai) : [r.galat]).map((t) => {
      const li = document.createElement("li");
      li.textContent = t;
      return li;
    }),
  );
  const d = bacaDaftarKorban(mesin.korbanJson());
  const badan = el<HTMLTableSectionElement>("badan-korban");
  if (!d.ok) {
    pesan(d.galat, true);
    return;
  }
  badan.replaceChildren(
    ...urutkanKorban(d.nilai).map((k) => {
      const tr = document.createElement("tr");
      const t = tampilanKategori(k.kategori_sementara);
      const sel = [
        k.id_kartu,
        t.label + (k.konflik ? " (perlu triase ulang)" : ""),
        k.status !== null && adalahStatus(k.status) ? LABEL_STATUS[k.status] : "-",
        k.kode_wilayah ?? "-",
      ];
      for (const [i, isi] of sel.entries()) {
        const td = document.createElement("td");
        td.textContent = isi;
        if (i === 1) {
          td.style.background = t.latar;
          td.style.color = t.teks;
        }
        tr.append(td);
      }
      return tr;
    }),
  );
}

async function setelahUbah(mesin: MesinPort): Promise<void> {
  await penyimpananIndexedDb.simpan(mesin.simpan());
  tampilkan(mesin);
}

function catatOperasi(mesin: MesinPort, h: Hasil<Operasi>): boolean {
  if (!h.ok) {
    pesan(h.galat, true);
    return false;
  }
  mesin.catat(JSON.stringify(h.nilai), Date.now());
  return true;
}

function galatKeTeks(e: unknown): string {
  return e instanceof Error ? e.message : String(e);
}

async function mulai(): Promise<void> {
  const mesin = await bukaMesin(await penyimpananIndexedDb.muat(), idReplikaAcak);
  el<HTMLElement>("id-replika").textContent = String(mesin.idReplika);
  tampilkan(mesin);

  const tangani = (id: string, kerja: () => Promise<void> | void): void => {
    el<HTMLFormElement | HTMLButtonElement>(id).addEventListener(id.startsWith("form") ? "submit" : "click", (ev) => {
      ev.preventDefault();
      Promise.resolve()
        .then(kerja)
        .catch((e: unknown) => pesan(galatKeTeks(e), true));
    });
  };

  tangani("form-triase", async () => {
    const kategori = el<HTMLSelectElement>("kategori").value;
    const id = nilaiInput("id-kartu");
    if (adalahKategori(kategori)) {
      if (!catatOperasi(mesin, nilaiTriase(id, kategori))) return;
      pesan(`Korban ${id.trim()} dicatat sebagai ${kategori}.`);
    } else {
      const obs = observasiDariIsian({
        dapatBerjalan: dicentang("dapat-berjalan"),
        bernapasSpontan: dicentang("bernapas"),
        bernapasSetelahJalanNapasDibuka: dicentang("bernapas-setelah-dibuka"),
        lajuNapas: nilaiInput("laju-napas"),
        nadiRadialTeraba: dicentang("nadi-radial"),
        pengisianKapilerDetik: nilaiInput("kapiler"),
        mengikutiPerintah: dicentang("ikuti-perintah"),
      });
      if (!obs.ok) {
        pesan(obs.galat, true);
        return;
      }
      const hasil = mesin.nilaiStart(id, JSON.stringify(obs.nilai), Date.now());
      pesan(`Hasil START untuk ${id.trim()}: ${hasil}.`);
    }
    const status = el<HTMLSelectElement>("status").value;
    if (adalahStatus(status)) catatOperasi(mesin, ubahStatus(id, status as Status));
    await setelahUbah(mesin);
  });

  tangani("form-stok", async () => {
    const arah = el<HTMLSelectElement>("arah-stok").value;
    const n = Number(nilaiInput("jumlah-stok"));
    const op =
      arah === "minta"
        ? permintaan(nilaiInput("posko"), nilaiInput("barang"), n, false)
        : stok(nilaiInput("posko"), nilaiInput("barang"), n, arah === "keluar" ? "keluar" : "masuk");
    if (!catatOperasi(mesin, op)) return;
    pesan("Perubahan logistik dicatat.");
    await setelahUbah(mesin);
  });

  tangani("tombol-ringkasan", () => unduh(`ringkasan-${mesin.idReplika}.ringkasan`, mesin.ringkasanSinkron(), "application/cbor"));

  tangani("tombol-ekspor", async () => {
    const ringkasanPeer = await bacaBerkas("berkas-ringkasan-peer");
    if (ringkasanPeer === null) {
      pesan("Pilih berkas ringkasan milik perangkat tujuan terlebih dahulu.", true);
      return;
    }
    const paket = mesin.siapkanPaket(ringkasanPeer, KAPASITAS_KURIR, Date.now());
    const rincian = bacaRincianPaket(paket.rincianJson);
    unduh(`paket-${mesin.idReplika}.paket`, paket.bait, "application/cbor");
    if (rincian.ok) {
      const [p0, p1, p2] = rincian.nilai.per_prioritas;
      pesan(`Paket berisi P0 ${p0}, P1 ${p1}, P2 ${p2}; ${rincian.nilai.ditinggal} tidak dimuat.`);
    }
  });

  tangani("tombol-impor", async () => {
    const bait = await bacaBerkas("berkas-paket");
    if (bait === null) {
      pesan("Pilih berkas paket terlebih dahulu.", true);
      return;
    }
    const h = bacaHasilImpor(mesin.terapkanPaket(bait, Date.now()));
    pesan(h.ok ? teksHasilImpor(h.nilai) : h.galat, !h.ok);
    await setelahUbah(mesin);
  });

  tangani("tombol-csv", () => unduh("korban.csv", mesin.korbanCsv(), "text/csv"));
}

mulai().catch((e: unknown) => pesan(`Aplikasi gagal dimuat: ${galatKeTeks(e)}`, true));

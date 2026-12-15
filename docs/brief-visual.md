# Brief Visual: Social Preview dan Diagram Arsitektur

Dokumen ini adalah acuan untuk menyusun atau menyempurnakan aset visual `triage-air-offline` di Adobe Express. Draf vektor siap pakai:

| Aset | Berkas | Ukuran |
| --- | --- | --- |
| Social Preview GitHub | [`social-preview.svg`](social-preview.svg), [`social-preview.png`](social-preview.png) | 1280 × 640 px |
| Diagram arsitektur (gambar pelengkap diagram Mermaid di README) | [`arsitektur.svg`](arsitektur.svg), [`arsitektur.png`](arsitektur.png) | 1280 × 600 px |

Seluruh aset memakai sistem visual yang sama dengan repositori lain di portofolio Persimpangan Teknologi, sehingga hanya warna aksen dan ornamen yang berubah antar-repositori.

## Arah visual

Latar biru tua bergradasi dengan kisi tipis menandai konteks teknis. Ornamen jaringan simpul di sisi kanan menggambarkan perangkat posko yang terhubung sesekali; kotak kuning kecil pada sambungan menggambarkan paket yang dibawa kurir. Empat warna START tampil sebagai pita kategori. Diagram tiga blok memakai kartu transparan dengan garis aksen di tepi atas.

Tidak ada angka statistik bencana, logo instansi pemerintah, atau foto korban pada aset ini.

## Warna

Warna kategori sama dengan konstanta `TAMPILAN_KATEGORI` di `web/src/domain/triase.ts`. Rasio kontras dihitung dengan rumus WCAG 2.x terhadap warna latar tergelap dan terterang (`#081322` dan `#0F2A44`); nilai yang dicantumkan adalah yang terendah.

| Token | Nilai | Pemakaian | Kontras terendah |
| --- | --- | --- | --- |
| Latar awal | `#081322` | Gradasi, sudut kiri atas | — |
| Latar akhir | `#0F2A44` | Gradasi, sudut kanan bawah | — |
| Teks utama | `#F1F5F9` | Judul, judul kartu | 13,36 : 1 |
| Teks sekunder | `#B4C4D6` | Subjudul, isi kartu | 8,23 : 1 |
| Teks tersier | `#8299B2` | Kaki gambar, panah | 4,98 : 1 |
| Aksen Core | `#4DABF7` | Garis kartu Core, label kode | 5,91 : 1 |
| Aksen Jembatan dan repositori | `#3BC9DB` | Garis kartu Jembatan, label atas, ornamen | 7,36 : 1 |
| Aksen Adapter | `#B197FC` | Garis kartu Adapter | 6,06 : 1 |
| Paket | `#FFD43B` | Kotak kecil pada ornamen jaringan | Ornamen, tanpa teks |

| Kategori START | Latar | Teks | Kontras |
| --- | --- | --- | --- |
| MERAH | `#B71C1C` | `#FFFFFF` | 6,57 : 1 |
| KUNING | `#F9A825` | `#1A1A1A` | 8,83 : 1 |
| HIJAU | `#1B5E20` | `#FFFFFF` | 7,87 : 1 |
| HITAM | `#212121` | `#FFFFFF` | 16,10 : 1; diberi garis tepi putih 35% agar terlihat di latar gelap |

Aksen pilar untuk Social Preview repositori lain: Kemanusiaan `#FF8787`, Pendidikan `#4DABF7`, Filsafat `#FFD43B`.

## Tipografi

| Tingkat | Fon | Ketebalan | Ukuran |
| --- | --- | --- | --- |
| Judul | Inter Display | Bold (700), jarak huruf −1 | 66 px |
| Label atas | Monospace (draf: DejaVu Sans Mono; Adobe Fonts: Source Code Pro) | Semibold (600), jarak huruf 2–2,5, huruf kapital | 15–17 px |
| Subjudul | Inter | Regular (400) | 24 px |
| Judul kartu | Inter Display | Bold (700) | 24–25 px |
| Label kode kartu | Monospace | Medium (500) | 15 px |
| Isi kartu | Inter | Regular (400) | 16–17 px |
| Kaki gambar | Inter | Medium (500) | 17 px |

Inter tersedia di Adobe Fonts dan Google Fonts.

## Tata letak Social Preview (1280 × 640)

Margin aman 80 px kiri dan kanan. Koordinat y adalah garis dasar teks.

| Elemen | Posisi |
| --- | --- |
| Label atas `PERSIMPANGAN TEKNOLOGI · KEMANUSIAAN #1` | x 80, y 92 |
| Judul `triage-air-offline` | x 80, y 160 |
| Subjudul dua baris | x 80, y 206 dan 240 |
| Pita START | Empat kotak 168 × 54 px, jarak 10 px, mulai x 80, y 272 |
| Kartu Core, Jembatan, Adapter | 342 × 176 px, y 360, x 80, 469, 858; garis aksen 5 px di tepi atas |
| Panah | Di tengah tinggi kartu, warna teks tersier |
| Garis pemisah | y 570, putih 10% |
| Kaki kiri `Rust · WebAssembly · TypeScript · Apache-2.0` | x 80, y 600 |
| Kaki kanan `START · UU No. 24 Tahun 2007` | x 1200, y 600, rata kanan |
| Ornamen jaringan | Area x 890–1240, y 40–300 |


## Langkah di Adobe Express

1. Buat desain baru dengan ukuran khusus sesuai tabel aset.
2. Impor berkas SVG sebagai lapisan acuan, lalu kunci lapisan tersebut.
3. Susun ulang teks dengan fon pada tabel Tipografi. Elemen bentuk (kartu, pita, ornamen) dapat dipakai langsung dari SVG.
4. Periksa bahwa tidak ada teks yang keluar dari margin aman.
5. Unduh sebagai PNG dan pastikan ukuran berkas di bawah 1 MB.
6. Simpan Social Preview sebagai `docs/social-preview.png`, lalu unggah di **Settings → General → Social preview**.

## Teks alternatif

> Judul triage-air-offline dengan subjudul tentang sinkronisasi triase korban dan logistik bencana berbasis CRDT tanpa jaringan. Di bawahnya empat kotak warna kategori START (merah, kuning, hijau, hitam) dan diagram tiga blok: Core, Jembatan, Adapter.

> Diagram arsitektur tiga blok. Core (triage-core) berisi domain korban dan START, CRDT, jam logika hibrida, bundle berprioritas, dan format paket, tanpa I/O. Jembatan berisi modul WebAssembly dan CLI. Adapter berisi antarmuka TypeScript, penyimpanan, dan transport paket. Adapter memanggil Jembatan, Jembatan memanggil Core. Di bawahnya alur sinkron lima langkah: ringkasan peer, delta yang belum dimiliki, paket berprioritas, kurir atau jaringan, impor idempoten.

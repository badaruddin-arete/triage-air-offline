# Panduan Unggah dan Konfigurasi GitHub

Panduan ini dijalankan sendiri oleh pemilik repositori di komputer lokal. Seluruh perintah memakai Git dan GitHub CLI (`gh`) yang sudah masuk ke akun `badaruddin-arete`. Repositori diasumsikan bernama `triage-air-offline`.

Periksa kode dan hasil pengujian lokal sebelum langkah 1.

## 0. Pemeriksaan lokal

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cd web && npm ci && npm run wasm && npm run typecheck && npm test && npm run build && cd ..
```

### Tautan halaman Notion

Badge Notion di bagian atas `README.md`, subbagian "Dokumentasi Riset & Catatan Desain", dan `docs/ARSITEKTUR.md` menautkan halaman pelacak yang sudah dipublikasikan: https://salt-pisces-192.notion.site/43795901f67181599887d190886a27c9. Alamat ini memakai ID halaman, sehingga tetap berlaku bila judul halaman diubah. Bila halaman dipindah ke situs Notion lain, ganti alamat tersebut di ketiga tempat.

## 1. Membuat repositori dan unggahan pertama

```sh
git init -b main
git add .
git commit -m "Rilis awal triage-air-offline v1.0.0"
gh repo create badaruddin-arete/triage-air-offline --public --source . --remote origin --push \
  --description "Sinkronisasi triase START dan logistik bencana berbasis CRDT untuk perangkat tanpa jaringan"
gh repo edit badaruddin-arete/triage-air-offline \
  --add-topic crdt --add-topic rust --add-topic webassembly --add-topic disaster-response \
  --add-topic triage --add-topic delay-tolerant-networking --add-topic indonesia
```

## 2. Codecov

1. Masuk ke Codecov dengan akun GitHub, lalu aktifkan repositori `triage-air-offline`.
2. Salin *upload token* repositori dari halaman pengaturan Codecov.
3. Simpan token sebagai *secret* GitHub (perintah meminta token secara interaktif):

```sh
gh secret set CODECOV_TOKEN --repo badaruddin-arete/triage-air-offline
```

Workflow CI tetap lulus bila unggahan cakupan gagal (`fail_ci_if_error: false`); ambang cakupan 85% tetap diperiksa oleh `cargo llvm-cov` dan Vitest.

## 3. GitHub Pages

Aktifkan Pages dengan sumber GitHub Actions, lalu jalankan workflow `pages.yml`:

```sh
gh api -X POST repos/badaruddin-arete/triage-air-offline/pages -f build_type=workflow
gh workflow run pages.yml --repo badaruddin-arete/triage-air-offline
gh run watch --repo badaruddin-arete/triage-air-offline
```

Bila Pages sudah aktif, perintah `POST` mengembalikan galat 409; gunakan `-X PUT` dengan argumen yang sama. Alamat demo: `https://badaruddin-arete.github.io/triage-air-offline/`.

## 4. Dependabot dan pelaporan celah keamanan

Berkas `.github/dependabot.yml` sudah tersedia. Aktifkan peringatan kerentanan, pembaruan keamanan otomatis, dan pelaporan celah secara privat:

```sh
gh api -X PUT repos/badaruddin-arete/triage-air-offline/vulnerability-alerts
gh api -X PUT repos/badaruddin-arete/triage-air-offline/automated-security-fixes
gh api -X PUT repos/badaruddin-arete/triage-air-offline/private-vulnerability-reporting
```

## 5. Social Preview

GitHub belum menyediakan API untuk gambar Social Preview. Unggah `docs/social-preview.png` (1280×640 px) melalui **Settings → General → Social preview → Edit → Upload an image**.

## 6. Rilis v1.0.0 dan DOI Zenodo

1. Masuk ke Zenodo dengan akun GitHub, buka **GitHub** pada menu akun, lalu aktifkan sakelar untuk `badaruddin-arete/triage-air-offline`. Zenodo membaca metadata dari `CITATION.cff`.
2. Buat rilis:

```sh
gh release create v1.0.0 --repo badaruddin-arete/triage-air-offline \
  --title "triage-air-offline v1.0.0" \
  --notes "Rilis pertama. Lihat bagian Batasan Teknis v1.0 & Peta Jalan v1.1 pada README."
```

3. Setelah Zenodo menerbitkan DOI, tambahkan baris berikut ke `CITATION.cff` di bawah `version`, ganti `NOMOR` dengan nomor rekaman Zenodo, lalu tambahkan lencana DOI di README:

```yaml
doi: 10.5281/zenodo.NOMOR
```

```markdown
[![DOI](https://zenodo.org/badge/DOI/10.5281/zenodo.NOMOR.svg)](https://doi.org/10.5281/zenodo.NOMOR)
```

## 7. Pemeriksaan akhir

```sh
gh run list --repo badaruddin-arete/triage-air-offline --limit 5
gh api repos/badaruddin-arete/triage-air-offline/pages --jq .html_url
```

Matriks CI menjalankan Ubuntu, Windows, dan macOS dengan Rust stabil serta Ubuntu dengan Rust 1.88 (MSRV). Job Windows dan macOS baru berjalan untuk pertama kali di GitHub Actions; periksa hasilnya setelah unggahan pertama.

// Membangun modul WebAssembly dan binding JavaScript untuk peramban (pkg/) dan Node (pkg-node/).
// Ditulis sebagai skrip Node agar berjalan sama di cmd, PowerShell, dan shell Unix.
import { execFileSync } from "node:child_process";
import { writeFileSync } from "node:fs";
import path from "node:path";

const akarRepositori = path.resolve(import.meta.dirname, "..", "..");
const direktoriTarget = process.env.CARGO_TARGET_DIR ?? path.join(akarRepositori, "target");
const berkasWasm = path.join(direktoriTarget, "wasm32-unknown-unknown", "release", "triage_wasm.wasm");

jalankan("cargo", ["build", "-p", "triage-wasm", "--release", "--target", "wasm32-unknown-unknown"]);
jalankan("wasm-bindgen", ["--target", "web", "--out-dir", "pkg", berkasWasm]);
jalankan("wasm-bindgen", ["--target", "nodejs", "--out-dir", "pkg-node", berkasWasm]);
writeFileSync(path.join("pkg-node", "package.json"), '{"type":"commonjs"}\n');

function jalankan(perintah, argumen) {
  execFileSync(perintah, argumen, { stdio: "inherit" });
}

// Menyalin binding WebAssembly (pkg/) ke hasil build (dist/pkg/) tanpa bergantung pada `cp`.
import { cpSync, rmSync } from "node:fs";

rmSync("dist/pkg", { recursive: true, force: true });
cpSync("pkg", "dist/pkg", { recursive: true });

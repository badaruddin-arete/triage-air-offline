export type Hasil<T> = { readonly ok: true; readonly nilai: T } | { readonly ok: false; readonly galat: string };

export const berhasil = <T>(nilai: T): Hasil<T> => ({ ok: true, nilai });
export const gagal = <T>(galat: string): Hasil<T> => ({ ok: false, galat });

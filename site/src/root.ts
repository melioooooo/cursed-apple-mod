import type { Lang } from "./shots";
declare const __BASE__: string;

/** Prefix of every public file for a page: the French page lives in fr/. */
export function rootFor(lang: Lang): string {
  const base = __BASE__;
  return base === "./" && lang === "fr" ? "../" : base;
}

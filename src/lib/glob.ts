/** Совпадение имени с glob-шаблоном без учёта регистра: `*`, `?`. Как в Rust-классификаторе. */
export function globMatch(pattern: string, name: string): boolean {
  const p = [...pattern.trim().toLowerCase()];
  const n = [...name.toLowerCase()];
  let pi = 0;
  let ni = 0;
  let star = -1;
  let mark = 0;

  while (ni < n.length) {
    if (pi < p.length && (p[pi] === "?" || p[pi] === n[ni])) {
      pi++;
      ni++;
    } else if (pi < p.length && p[pi] === "*") {
      star = pi;
      pi++;
      mark = ni;
    } else if (star >= 0) {
      pi = star + 1;
      mark++;
      ni = mark;
    } else {
      return false;
    }
  }
  while (pi < p.length && p[pi] === "*") pi++;
  return pi === p.length;
}

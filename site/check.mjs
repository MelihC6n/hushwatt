// Fails on broken local links, missing hreflang return links, or bad titles and texts.
import { existsSync, readdirSync, readFileSync, statSync } from "node:fs";
import { dirname, join, relative } from "node:path";
import { fileURLToPath } from "node:url";
import { langs } from "./content.mjs";
const root = fileURLToPath(new URL("../dist-site/", import.meta.url)), bad = [];
const walk = d => readdirSync(d).flatMap(f => statSync(join(d, f)).isDirectory() ? walk(join(d, f)) : join(d, f));
const files = walk(root).filter(f => f.endsWith("index.html")), info = new Map();
for (const f of files) {
  const h = readFileSync(f, "utf8"), where = relative(root, f);
  const one = r => h.match(r)?.[1];
  const url = one(/rel="canonical" href="([^"]+)"/), title = one(/<title>([^<]+)/), desc = one(/name="description" content="([^"]+)/);
  if (title.length > 75) bad.push(`${where}: title ${title.length}`);
  if (desc.length > 180) bad.push(`${where}: description ${desc.length}`);
  if (h.match(/<h1/g)?.length !== 1) bad.push(`${where}: h1`);
  if (/undefined|\[object/.test(h)) bad.push(`${where}: undefined`);
  for (const [, l] of h.matchAll(/(?:href|src)="(\.[^"#?]*)[^"]*"/g)) {
    const p = join(dirname(f), l);
    if (!existsSync(p.endsWith("\\") || p.endsWith("/") || l.endsWith("/") ? join(p, "index.html") : p)) bad.push(`${where}: ${l}`);
  }
  info.set(url, [...h.matchAll(/hreflang="([^"]+)" href="(https[^"]+)"/g)].filter(m => m[1] !== "x-default").map(m => m[2]));
}
for (const [u, alts] of info) for (const a of alts) if (!info.get(a)?.includes(u)) bad.push(`${u}: no return link from ${a}`);
const keys = Object.keys(langs.en);
for (const [l, t] of Object.entries(langs)) for (const k of keys) if (t[k] === undefined || Array.isArray(langs.en[k]) && t[k].length !== langs.en[k].length) bad.push(`${l}: ${k}`);
console.log(bad.length ? bad.join("\n") : `${files.length} pages ok`);
process.exit(bad.length ? 1 : 0);

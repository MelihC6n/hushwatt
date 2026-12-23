// Builds the static site into dist-site: `node site/build.mjs`. No dependencies.
import { cpSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { createHash } from "node:crypto";
import { guides, langs } from "./content.mjs";
const repo = process.env.GITHUB_REPOSITORY || "MelihC6n/hushwatt";
const [owner, name] = repo.split("/");
const base = `https://${owner.toLowerCase()}.github.io/${name}/`, src = `https://github.com/${repo}`;
const file = `${src}/releases/latest/download/HushWatt-Setup.exe`;
const out = new URL("../dist-site/", import.meta.url), here = new URL("./", import.meta.url);
const esc = s => s.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/"/g, "&quot;");
const icons = [
  '<path d="M13.5 1.5 4 13.8h6.8l-1 8.7L20 9.6h-7.1z"/>',
  '<circle cx="12" cy="12" r="9" fill="none" stroke="currentColor" stroke-width="2.4"/><path d="M12 2.6a9.4 9.4 0 0 1 0 18.8z"/>',
  '<path d="M12.6 3.5A9.4 9.4 0 1 0 20.5 14 8 8 0 0 1 12.6 3.5z"/>',
].map(p => `<svg viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">${p}</svg>`);
const github = '<svg viewBox="0 0 16 16" width="20" height="20" fill="currentColor" aria-hidden="true"><path d="M8 0c4.42 0 8 3.58 8 8a8.013 8.013 0 0 1-5.45 7.59c-.4.08-.55-.17-.55-.38 0-.27.01-1.13.01-2.2 0-.75-.25-1.23-.54-1.48 1.78-.2 3.65-.88 3.65-3.95 0-.88-.31-1.59-.82-2.15.08-.2.36-1.02-.08-2.12 0 0-.67-.22-2.2.82-.64-.18-1.32-.27-2-.27-.68 0-1.36.09-2 .27-1.53-1.03-2.2-.82-2.2-.82-.44 1.1-.16 1.92-.08 2.12-.51.56-.82 1.28-.82 2.15 0 3.06 1.86 3.75 3.64 3.95-.23.2-.44.55-.51 1.07-.46.21-1.61.55-2.33-.66-.15-.24-.6-.83-1.23-.82-.67.01-.27.38.01.53.34.19.73.9.82 1.13.16.45.68 1.31 2.69.94 0 .67.01 1.3.01 1.49 0 .21-.15.45-.55.38A7.995 7.995 0 0 1 0 8c0-4.42 3.58-8 8-8Z"/></svg>';
const globe = '<svg viewBox="0 0 24 24" width="19" height="19" fill="none" stroke="currentColor" stroke-width="1.8" aria-hidden="true"><circle cx="12" cy="12" r="9"/><path d="M3 12h18M12 3c3 3 3.6 6 3.6 9s-.6 6-3.6 9c-3-3-3.6-6-3.6-9S9 6 12 3z"/></svg>';
// Browsers keep the stylesheet for 10 minutes; a new address keeps it in step with the page.
const css = `style.css?v=${createHash("sha256").update(readFileSync(new URL("style.css", here))).digest("hex").slice(0, 8)}`;
const pages = [];

/** alts: [language, path] for every version of the page, itself included. */
function page(lang, path, alts, title, desc, main, extra = "") {
  const t = langs[lang], up = "../".repeat(path.split("/").length - 1) || "./";
  const alt = [...alts, ["x-default", alts.find(a => a[0] === "en")[1]]].map(([l, p]) => `<link rel="alternate" hreflang="${l}" href="${base}${p}">`).join("\n");
  const html = `<!doctype html>
<html lang="${lang}"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>${esc(title)}</title><meta name="description" content="${esc(desc)}">
<link rel="canonical" href="${base}${path}">
${alt}
<meta property="og:type" content="website"><meta property="og:title" content="${esc(title)}"><meta property="og:description" content="${esc(desc)}"><meta property="og:url" content="${base}${path}"><meta property="og:image" content="${base}og.png"><meta name="twitter:card" content="summary_large_image">
<link rel="icon" href="${up}icon.svg" type="image/svg+xml"><link rel="icon" href="${up}favicon.ico" sizes="any"><link rel="stylesheet" href="${up}${css}">${extra}</head><body>
<header><div class="in"><a class="logo" href="${up}${t.dir ? t.dir + "/" : ""}"><img src="${up}icon.svg" alt="" width="30" height="30">HushWatt</a>
<details class="langs"><summary aria-label="${esc(t.language)}: ${t.name}">${globe}<span>${t.name}</span></summary><nav aria-label="${esc(t.language)}">${alts.map(([l, p]) => `<a href="${up}${p}" lang="${l}" hreflang="${l}"${l === lang ? ' aria-current="page"' : ""}>${langs[l].name}</a>`).join("")}</nav></details>
<a href="${src}">${github}GitHub</a></div></header>
<main>${main(up)}</main>
<footer><div class="in"><p class="credits"><span>${t.by.replace("{}", `<a href="https://github.com/${owner}">${owner}</a>`)}</span><a href="${src}/blob/main/LICENSE">${esc(t.license)}</a><a href="${src}">${esc(t.src)}</a></p><p>${esc(t.foot)}</p></div></footer>
<script>{const d=document.querySelector("details.langs");addEventListener("click",e=>{if(!d.contains(e.target))d.open=false});addEventListener("keydown",e=>{if(e.key==="Escape"&&d.open){d.open=false;d.querySelector("summary").focus()}})}</script>
</body></html>`;
  mkdirSync(new URL(path, out), { recursive: true });
  writeFileSync(new URL(path + "index.html", out), html);
  pages.push({ path, alts });
}

mkdirSync(out, { recursive: true });
const homes = Object.entries(langs).map(([l, t]) => [l, t.dir ? t.dir + "/" : ""]);
const guidePath = (g, l) => `${l === "en" ? "" : l + "/"}${g[l].slug}/`;
for (const [lang, t] of Object.entries(langs)) {
  const gl = guides[0][lang] ? lang : "en";
  // Power, temperature and speed per mode, as measured.
  const data = [[51, 97, 100], [46, 97, 98], [27, 65, 76]];
  const pct = n => lang === "tr" ? `%${n}` : `${n}${["de", "es", "fr"].includes(lang) ? "\u00a0" : ""}%`;
  const show = data.map(([w, c, s]) => [`${w} W`, `${c} °C`, pct(s)]);
  const ld = { "@context": "https://schema.org", "@type": "SoftwareApplication", name: "HushWatt", description: t.desc, operatingSystem: "Windows 11", applicationCategory: "UtilitiesApplication", offers: { "@type": "Offer", price: "0", priceCurrency: "USD" }, downloadUrl: file, url: base + (t.dir ? t.dir + "/" : ""), inLanguage: lang, license: "https://opensource.org/license/mit" };
  page(lang, t.dir ? t.dir + "/" : "", homes, t.title, t.desc, up => `
<section class="hero" id="hero"><div class="in"><div><h1>${esc(t.h1)}</h1><p>${esc(t.lead)}</p><div class="cta"><a class="btn main" href="${file}">${esc(t.dl)}</a><a class="btn alt" href="${src}">${esc(t.src)}</a></div><p class="fine">${esc(t.meta)}</p></div>
<div class="demo"><div class="now"><span class="tile" id="tile">${icons[2]}</span><div class="stack">${t.modes.map((m, i) => `<div${i === 2 ? ' class="on"' : ""}><b>${esc(m)}</b><span>${esc(t.what[i])}</span></div>`).join("")}</div></div>
<div class="seg" role="radiogroup" aria-label="HushWatt">${t.modes.map((m, i) => `<button type="button" role="radio" aria-checked="${i === 2}" tabindex="${i === 2 ? 0 : -1}">${icons[i]}${esc(m)}</button>`).join("")}</div>
${[t.power, t.temp, t.speed].map((l, i) => `<div class="bar"><span>${esc(l)}</span><b>${show[2][i]}</b><i style="--w:${i ? data[2][i] : Math.round(data[2][0] / 51 * 100)}%"></i></div>`).join("")}
<small>${esc(t.measured)}</small></div></div></section>
<div class="in two show"><div><section><h2>${esc(t.truthH)}</h2><p>${esc(t.truthP)}</p></section><section><h2>${esc(t.quietH)}</h2><p>${esc(t.quietP)}</p></section></div><img class="shot" src="${up}app-${lang}.png" alt="${esc(t.shot)}" width="360" height="360" loading="lazy"></div>
<div class="soft"><div class="in two"><section><h2>${esc(t.factsH)}</h2><ul>${t.facts.map(f => `<li>${esc(f)}</li>`).join("")}</ul></section><section><h2>${esc(t.limitsH)}</h2><ul>${t.limits.map(f => `<li>${esc(f)}</li>`).join("")}</ul></section></div></div>
<section class="in two"><h2>${esc(t.guidesH)}</h2><ul class="guides">${guides.map(g => `<li><a href="${up}${guidePath(g, gl)}"${gl === lang ? "" : ' hreflang="en"'}>${esc(g[gl].title)}${t.inEnglish}</a></li>`).join("")}</ul></section>
<script>{const D=${JSON.stringify({ d: data, s: show })},I=${JSON.stringify(icons)},$=i=>document.getElementById(i),b=[...document.querySelectorAll('.seg button')],r=[...document.querySelectorAll('.bar')],x=[...document.querySelectorAll('.stack>div')];
const set=i=>{b.forEach((x,j)=>{x.setAttribute('aria-checked',i===j);x.tabIndex=i===j?0:-1});$('hero').style.setProperty('--m',['var(--p)','var(--b)','var(--q)'][i]);$('tile').innerHTML=I[i];x.forEach((y,j)=>y.classList.toggle('on',i===j));r.forEach((x,j)=>{x.querySelector('b').textContent=D.s[i][j];x.querySelector('i').style.setProperty('--w',(j?D.d[i][j]:D.d[i][0]/51*100)+'%')})};
b.forEach((x,i)=>{x.onclick=()=>set(i);x.onkeydown=e=>{const n={ArrowRight:1,ArrowDown:1,ArrowLeft:2,ArrowUp:2}[e.key];if(n){e.preventDefault();const k=(i+n)%3;set(k);b[k].focus()}}})}</script>`,
    `\n<script type="application/ld+json">${JSON.stringify(ld)}</script>`);
}
for (const g of guides) for (const lang of ["en", "tr"]) {
  const t = langs[lang], a = g[lang];
  page(lang, guidePath(g, lang), ["en", "tr"].map(l => [l, guidePath(g, l)]), a.title, a.desc, up =>
    `<article class="in"><h1>${esc(a.title)}</h1>${a.body}<div class="card"><h2 style="margin-top:0">HushWatt</h2><p>${esc(t.lead)}</p><a class="btn" href="${up}${t.dir ? t.dir + "/" : ""}">${esc(t.home)}</a></div></article>`);
}
writeFileSync(new URL("sitemap.xml", out), `<?xml version="1.0" encoding="UTF-8"?>
<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9" xmlns:xhtml="http://www.w3.org/1999/xhtml">
${pages.map(p => `<url><loc>${base}${p.path}</loc>${p.alts.map(([l, q]) => `<xhtml:link rel="alternate" hreflang="${l}" href="${base}${q}"/>`).join("")}</url>`).join("\n")}
</urlset>
`);
writeFileSync(new URL("404.html", out), `<!doctype html><html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width"><meta name="robots" content="noindex"><title>Page not found - HushWatt</title><link rel="stylesheet" href="${base}${css}"><article class="in"><h1>Page not found</h1><p><a href="${base}">Go to the HushWatt home page</a></p></article></html>`);
writeFileSync(new URL("icon.svg", out), `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><rect width="24" height="24" rx="5.4" fill="#7443c0"/><g fill="#fff" transform="translate(4.8 4.8) scale(.6)"><path d="M12.6 3.5A9.4 9.4 0 1 0 20.5 14 8 8 0 0 1 12.6 3.5z"/></g></svg>`);
for (const f of ["style.css", "og.png", ...Object.keys(langs).map(l => `app-${l}.png`)]) cpSync(new URL(f, here), new URL(f, out));
cpSync(new URL("../assets/icon.ico", here), new URL("favicon.ico", out));
console.log(`${pages.length} pages for ${base}`);

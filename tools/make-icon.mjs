// Packs the BGRA files from `cargo run --example icon -- <folder>` into assets/icon.ico.
import { readdirSync, readFileSync, writeFileSync } from "node:fs";
import { crc32, deflateSync } from "node:zlib";
const dir = process.argv[2];
const chunk = (type, data) => {
  const body = Buffer.concat([Buffer.from(type), data]), len = Buffer.alloc(4), crc = Buffer.alloc(4);
  len.writeUInt32BE(data.length); crc.writeUInt32BE(crc32(body));
  return Buffer.concat([len, body, crc]);
};
const images = readdirSync(dir).filter(f => f.endsWith(".bgra")).map(f => {
  const n = parseInt(f), px = readFileSync(`${dir}/${f}`), rows = Buffer.alloc(n * (n * 4 + 1));
  for (let y = 0; y < n; y++) for (let x = 0; x < n; x++) {
    const i = (y * n + x) * 4, o = y * (n * 4 + 1) + 1 + x * 4;
    rows[o] = px[i + 2]; rows[o + 1] = px[i + 1]; rows[o + 2] = px[i]; rows[o + 3] = px[i + 3];
  }
  const head = Buffer.alloc(13);
  head.writeUInt32BE(n, 0); head.writeUInt32BE(n, 4); head[8] = 8; head[9] = 6;
  return { n, png: Buffer.concat([Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]), chunk("IHDR", head), chunk("IDAT", deflateSync(rows, { level: 9 })), chunk("IEND", Buffer.alloc(0))]) };
}).sort((a, b) => a.n - b.n);
const head = Buffer.alloc(6 + 16 * images.length);
head.writeUInt16LE(1, 2); head.writeUInt16LE(images.length, 4);
let at = head.length;
images.forEach(({ n, png }, i) => {
  const o = 6 + 16 * i;
  head[o] = head[o + 1] = n % 256; head.writeUInt16LE(1, o + 4); head.writeUInt16LE(32, o + 6);
  head.writeUInt32LE(png.length, o + 8); head.writeUInt32LE(at, o + 12); at += png.length;
});
writeFileSync(new URL("../assets/icon.ico", import.meta.url), Buffer.concat([head, ...images.map(i => i.png)]));

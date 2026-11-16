// One-off: pull the base64 images out of designs/Soultek-Landing-Page.svg so they can live in
// SPEC/assets (never hotlinked). Not part of the app build.
import { readFileSync, writeFileSync, mkdirSync } from "node:fs";

const svg = readFileSync("designs/Soultek-Landing-Page.svg", "utf8");
const out = "SPEC/assets/soultek";
mkdirSync(out, { recursive: true });

const re = /<image([^>]*?)xlink:href="data:image\/(jpeg|png);base64,([^"]+)"/g;
let match;
let index = 0;
const found = [];
while ((match = re.exec(svg)) !== null) {
  const attrs = match[1];
  const ext = match[2] === "jpeg" ? "jpg" : "png";
  const width = Number((attrs.match(/width="(\d+)"/) || [])[1] || 0);
  const height = Number((attrs.match(/height="(\d+)"/) || [])[1] || 0);
  const name = `svg-${String(index).padStart(2, "0")}.${ext}`;
  writeFileSync(`${out}/${name}`, Buffer.from(match[3], "base64"));
  found.push({ name, width, height });
  index += 1;
}
console.log(JSON.stringify(found, null, 1));

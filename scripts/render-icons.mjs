#!/usr/bin/env node
/**
 * Renders the checked-in launcher/tile icons for the three Rust apps from a
 * single SVG per app. Run from the repo root:
 *
 *   node mobile/scripts/render-icons.mjs
 *
 * The generated PNGs are committed so the mirrored app repositories (which do
 * not include the monorepo node_modules) can bundle without Node.
 */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import sharp from "sharp";

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");

const APPS = [
  {
    dir: "ignite-mobile",
    letter: "I",
    accent: "#2f6bf0",
    label: "Ignite",
  },
  {
    dir: "ignite-admin-mobile",
    letter: "A",
    accent: "#0f9b8e",
    label: "Ignite Admin",
  },
  {
    dir: "elizon-discoverer",
    letter: "e",
    accent: "#2f6bf0",
    label: "elizon",
  },
];

const SIZES = [16, 24, 32, 48, 64, 128, 256, 512, 1024];
const TILES = [
  ["Square44x44Logo.png", 44],
  ["Square150x150Logo.png", 150],
  ["StoreLogo.png", 50],
  ["Wide310x150Logo.png", 310, 150],
  ["BadgeLogo.png", 24],
];

function svg({ letter, accent, label }) {
  const big = label === "elizon" ? 430 : 470;
  return `<svg xmlns="http://www.w3.org/2000/svg" width="1024" height="1024" viewBox="0 0 1024 1024">
  <defs>
    <linearGradient id="bg" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0" stop-color="#111114"/>
      <stop offset="1" stop-color="#050506"/>
    </linearGradient>
    <linearGradient id="ring" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0" stop-color="${accent}"/>
      <stop offset="1" stop-color="${accent}99"/>
    </linearGradient>
  </defs>
  <rect width="1024" height="1024" rx="224" fill="url(#bg)"/>
  <rect x="34" y="34" width="956" height="956" rx="196" fill="none" stroke="url(#ring)" stroke-width="10" opacity="0.55"/>
  <circle cx="512" cy="512" r="318" fill="none" stroke="${accent}" stroke-width="14" opacity="0.18"/>
  <text x="512" y="512" text-anchor="middle" dominant-baseline="central"
    font-family="Inter, 'Segoe UI', system-ui, -apple-system, Arial, sans-serif"
    font-size="${big}" font-weight="700" fill="#fafafa" letter-spacing="-18">${letter}</text>
</svg>`;
}

for (const app of APPS) {
  const base = path.join(ROOT, app.dir);
  const assets = path.join(base, "assets");
  const windows = path.join(base, "packaging", "windows", "assets");
  fs.mkdirSync(assets, { recursive: true });
  fs.mkdirSync(windows, { recursive: true });
  const source = Buffer.from(svg(app));
  await sharp(source).png().toFile(path.join(assets, "source.png"));
  await sharp(source).resize(1024, 1024).png().toFile(path.join(assets, "icon.png"));
  for (const size of SIZES) {
    await sharp(source).resize(size, size).png().toFile(path.join(assets, `${size}x${size}.png`));
  }
  for (const [name, width, height] of TILES) {
    await sharp(source).resize(width, height ?? width).png().toFile(path.join(windows, name));
  }
  console.log(`icons: ${app.dir}`);
}

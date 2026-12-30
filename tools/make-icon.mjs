import { deflateSync } from 'zlib'
import { writeFileSync, mkdirSync } from 'fs'
import { dirname } from 'path'

const SIZE = 1024
const S = 4 // supersampling factor
const W = SIZE * S

// --- tiny PNG encoder (non-interlaced, 8-bit RGBA) ---
const CRC_TABLE = (() => {
  const t = new Int32Array(256)
  for (let n = 0; n < 256; n++) {
    let c = n
    for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1
    t[n] = c
  }
  return t
})()
function crc32(buf) {
  let c = 0xffffffff
  for (let i = 0; i < buf.length; i++) c = CRC_TABLE[(c ^ buf[i]) & 0xff] ^ (c >>> 8)
  return (c ^ 0xffffffff) >>> 0
}
function chunk(type, data) {
  const len = Buffer.alloc(4)
  len.writeUInt32BE(data.length)
  const typeBuf = Buffer.from(type, 'ascii')
  const crc = Buffer.alloc(4)
  crc.writeUInt32BE(crc32(Buffer.concat([typeBuf, data])))
  return Buffer.concat([len, typeBuf, data, crc])
}
function encodePNG(width, height, rgba) {
  const ihdr = Buffer.alloc(13)
  ihdr.writeUInt32BE(width, 0)
  ihdr.writeUInt32BE(height, 4)
  ihdr[8] = 8 // bit depth
  ihdr[9] = 6 // color type RGBA
  const scanlines = []
  for (let y = 0; y < height; y++) {
    scanlines.push(0)
    for (let x = 0; x < width; x++) {
      const i = (y * width + x) * 4
      scanlines.push(rgba[i], rgba[i + 1], rgba[i + 2], rgba[i + 3])
    }
  }
  return Buffer.concat([
    Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]),
    chunk('IHDR', ihdr),
    chunk('IDAT', deflateSync(Buffer.from(scanlines), { level: 9 })),
    chunk('IEND', Buffer.alloc(0))
  ])
}

// --- raster buffer (S times resolution) ---
const buf = Buffer.alloc(W * W * 4)
function px(x, y, r, g, b, a = 255) {
  x = Math.round(x)
  y = Math.round(y)
  if (x < 0 || y < 0 || x >= W || y >= W) return
  const i = (y * W + x) * 4
  buf[i] = r
  buf[i + 1] = g
  buf[i + 2] = b
  buf[i + 3] = a
}
function inPoly(x, y, poly) {
  let inside = false
  for (let i = 0, j = poly.length - 1; i < poly.length; j = i++) {
    const xi = poly[i][0], yi = poly[i][1]
    const xj = poly[j][0], yj = poly[j][1]
    if (yi > y !== yj > y && x < ((xj - xi) * (y - yi)) / (yj - yi) + xi) inside = !inside
  }
  return inside
}
function inRoundRect(x, y, x0, y0, x1, y1, r) {
  if (x < x0 || x > x1 || y < y0 || y > y1) return false
  const cx = Math.min(Math.max(x, x0 + r), x1 - r)
  const cy = Math.min(Math.max(y, y0 + r), y1 - r)
  const dx = x - cx
  const dy = y - cy
  return dx * dx + dy * dy <= r * r
}
function fillPoly(poly, r, g, b, a = 255) {
  const minX = Math.max(0, Math.floor(Math.min(...poly.map((p) => p[0]))))
  const maxX = Math.min(W - 1, Math.ceil(Math.max(...poly.map((p) => p[0]))))
  const minY = Math.max(0, Math.floor(Math.min(...poly.map((p) => p[1]))))
  const maxY = Math.min(W - 1, Math.ceil(Math.max(...poly.map((p) => p[1]))))
  for (let y = minY; y <= maxY; y++) {
    for (let x = minX; x <= maxX; x++) {
      if (inPoly(x + 0.5, y + 0.5, poly)) px(x, y, r, g, b, a)
    }
  }
}
function fillRoundRect(x0, y0, x1, y1, r, col) {
  const minX = Math.max(0, Math.floor(x0))
  const maxX = Math.min(W - 1, Math.ceil(x1))
  const minY = Math.max(0, Math.floor(y0))
  const maxY = Math.min(W - 1, Math.ceil(y1))
  for (let y = minY; y <= maxY; y++) {
    for (let x = minX; x <= maxX; x++) {
      if (inRoundRect(x + 0.5, y + 0.5, x0, y0, x1, y1, r)) px(x, y, ...col)
    }
  }
}

// --- background: rounded indigo tile ---
const BG = [35, 40, 74]
const BG2 = [47, 52, 100]
const CREAM = [246, 234, 210]
const CREAM_SHADE = [222, 204, 170]
const GOLD = [224, 169, 78]
const INK = [28, 30, 52]

for (let y = 0; y < W; y++) {
  for (let x = 0; x < W; x++) {
    // subtle vertical gradient background
    const t = y / W
    const r = Math.round(BG[0] + (BG2[0] - BG[0]) * t)
    const g = Math.round(BG[1] + (BG2[1] - BG[1]) * t)
    const b = Math.round(BG[2] + (BG2[2] - BG[2]) * t)
    px(x, y, r, g, b, 255)
  }
}
// rounded corners (transparent outside the tile)
const tileR = 230 * S
for (let y = 0; y < W; y++) {
  for (let x = 0; x < W; x++) {
    const cx = Math.min(Math.max(x + 0.5, tileR), W - tileR)
    const cy = Math.min(Math.max(y + 0.5, tileR), W - tileR)
    const dx = x + 0.5 - cx
    const dy = y + 0.5 - cy
    if (dx * dx + dy * dy > tileR * tileR) px(x, y, 0, 0, 0, 0)
  }
}

// --- open book (cream pages + gold spine) ---
// page polygons in 1024-space, multiplied by S
const k = S
const left = [[292, 452], [512, 492], [512, 626], [292, 652]].map(([x, y]) => [x * k, y * k])
const right = [[512, 492], [732, 452], [732, 652], [512, 626]].map(([x, y]) => [x * k, y * k])
fillPoly(left, ...CREAM)
fillPoly(right, ...CREAM)
// page shading near the outer edges / bottom for depth
const leftShade = [[292, 560], [512, 600], [512, 626], [292, 652]].map(([x, y]) => [x * k, y * k])
fillPoly(leftShade, ...CREAM_SHADE, 255)
const rightShade = [[512, 600], [732, 560], [732, 652], [512, 626]].map(([x, y]) => [x * k, y * k])
fillPoly(rightShade, ...CREAM_SHADE, 255)
// gold spine
fillRoundRect(500 * k, 486 * k, 524 * k, 640 * k, 6 * k, GOLD)
// a couple of "text" lines on the pages, in shade color
const line1 = [[330, 520], [470, 540]].map(([x, y]) => [x * k, y * k])
const line2 = [[330, 560], [470, 580]].map(([x, y]) => [x * k, y * k])
const line3 = [[554, 540], [694, 520]].map(([x, y]) => [x * k, y * k])
const line4 = [[554, 580], [694, 560]].map(([x, y]) => [x * k, y * k])
fillPoly(line1, ...CREAM_SHADE)
fillPoly(line2, ...CREAM_SHADE)
fillPoly(line3, ...CREAM_SHADE)
fillPoly(line4, ...CREAM_SHADE)
// small gold accent dot above the book (like a spark)
for (let y = 250 * S; y < 330 * S; y++) {
  for (let x = 470 * S; x < 554 * S; x++) {
    const dx = x + 0.5 - 512 * k
    const dy = y + 0.5 - 290 * k
    if (dx * dx + dy * dy <= (34 * k) * (34 * k)) px(x, y, ...GOLD)
  }
}
// thin ink underline beneath the book
for (let y = 700 * S; y < 716 * S; y++) {
  for (let x = 360 * S; x < 664 * S; x++) {
    if (inRoundRect(x + 0.5, y + 0.5, 360 * k, 700 * k, 664 * k, 716 * k, 8 * k)) px(x, y, ...INK, 220)
  }
}

// --- downsample S x S blocks to SIZE ---
const out = Buffer.alloc(SIZE * SIZE * 4)
for (let y = 0; y < SIZE; y++) {
  for (let x = 0; x < SIZE; x++) {
    let r = 0, g = 0, b = 0, a = 0
    for (let j = 0; j < S; j++) {
      for (let i = 0; i < S; i++) {
        const si = ((y * S + j) * W + (x * S + i)) * 4
        r += buf[si]
        g += buf[si + 1]
        b += buf[si + 2]
        a += buf[si + 3]
      }
    }
    const n = S * S
    const o = (y * SIZE + x) * 4
    out[o] = Math.round(r / n)
    out[o + 1] = Math.round(g / n)
    out[o + 2] = Math.round(b / n)
    out[o + 3] = Math.round(a / n)
  }
}

import { join } from 'path'
import { fileURLToPath } from 'url'
const outPath = join(dirname(dirname(fileURLToPath(import.meta.url))), 'resources', 'icon.png')
mkdirSync(dirname(outPath), { recursive: true })
writeFileSync(outPath, encodePNG(SIZE, SIZE, out))
console.log('wrote', outPath, out.length, 'bytes')
const ALPHABET = 'abcdefghijklmnopqrstuvwxyz0123456789'

/** Short, URL-safe, collision-friendly id (same spirit as Inkdrop's `_id`s). */
export function uid(prefix = ''): string {
  const bytes = new Uint8Array(10)
  crypto.getRandomValues(bytes)
  let out = ''
  for (const b of bytes) out += ALPHABET[b % ALPHABET.length]
  return prefix ? `${prefix}_${out}` : out
}

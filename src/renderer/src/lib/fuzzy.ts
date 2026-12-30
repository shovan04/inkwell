export interface FuzzyResult {
  score: number
  /** Indices into the target string that matched, ascending. */
  indices: number[]
}

const SEPARATORS = new Set([' ', '/', '\\', '-', '_', ':', '.', '>', '(', ')', '[', ']', '#'])

/**
 * FZF-style subsequence matcher with a small dynamic program:
 * rewards consecutive characters, word-boundary starts and early matches,
 * penalises gaps. Returns null when the query is not a subsequence of the target.
 */
export function fuzzyMatch(query: string, target: string): FuzzyResult | null {
  const q = query.trim().toLowerCase()
  if (!q) return { score: 0, indices: [] }
  const t = target.toLowerCase()
  const m = q.length
  const n = t.length
  if (m > n) return null

  const NEG = -1e9
  // dp[i][j]: best score matching q[0..i] with q[i] matched at t[j]
  const dp: number[][] = Array.from({ length: m }, () => new Array<number>(n).fill(NEG))
  const prev: number[][] = Array.from({ length: m }, () => new Array<number>(n).fill(-1))

  const charScore = (i: number, j: number): number => {
    let s = 16
    if (j === 0 || SEPARATORS.has(t[j - 1])) s += 14
    else if (t[j - 1] === t[j - 1].toLowerCase() && t[j] !== t[j].toLowerCase() && /[a-z]/.test(t[j - 1])) s += 8
    if (i === 0 && j === 0) s += 6
    if (i === 0) s += Math.max(0, 6 - j)
    return s
  }

  for (let j = 0; j < n; j++) {
    if (t[j] === q[0]) dp[0][j] = charScore(0, j)
  }

  for (let i = 1; i < m; i++) {
    for (let j = i; j < n; j++) {
      if (t[j] !== q[i]) continue
      let best = NEG
      let bestK = -1
      for (let k = i - 1; k < j; k++) {
        if (dp[i - 1][k] <= NEG / 2) continue
        const gap = j - k - 1
        let s = dp[i - 1][k] + charScore(i, j)
        if (gap === 0) s += 16
        else s -= Math.min(18, gap * 3)
        if (s > best) {
          best = s
          bestK = k
        }
      }
      dp[i][j] = best
      prev[i][j] = bestK
    }
  }

  let bestScore = NEG
  let end = -1
  for (let j = 0; j < n; j++) {
    if (dp[m - 1][j] > bestScore) {
      bestScore = dp[m - 1][j]
      end = j
    }
  }
  if (end === -1) return null

  const indices: number[] = new Array<number>(m)
  let j = end
  for (let i = m - 1; i >= 0; i--) {
    indices[i] = j
    j = prev[i][j]
  }

  // Mild preference for shorter targets when scores are otherwise similar.
  const lengthPenalty = Math.max(0, n - 32) * 0.15
  return { score: bestScore - lengthPenalty, indices }
}

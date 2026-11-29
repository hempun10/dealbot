import { expect, test } from 'bun:test'
import { highlights, scoreText, strength } from './jevLib'

const answers = {
  intent: { type: 'score', score: 3.69, legend: { '0': 'Browsing', '1': 'Curious', '2': 'Interested', '3': 'Serious', '4': 'Ready' } },
  buyer_type: { type: 'choice', choice: 'ready_buyer', probabilities: { ready_buyer: 0.92, bargainer: 0.08 } },
  buyer_mood: { type: 'choice', choice: 'calm', confidence: 0.7, probabilities: { calm: 0.85, annoyed: 0.15 } },
  final_offer: { type: 'noul', noul: 0.8 },
  upset: { type: 'noul', noul: 0.1 },
}

test('reads the probability of the answer Jev gave', () => {
  expect(strength(answers.buyer_mood)).toBe(0.85)
  expect(strength(answers.intent)).toBeCloseTo(0.9225)
  expect(strength(answers.final_offer)).toBe(0.8)
  expect(scoreText(answers.intent)).toBe('3.7 / 4')
})

test('highlights type, intent, mood and only the yes answers', () => {
  expect(highlights(answers).map((h) => h.text)).toEqual(['ready buyer 92%', 'intent 3.7 / 4', 'calm', 'final offer 80%'])
})

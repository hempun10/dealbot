import { expect, test } from 'bun:test'
import { render, screen } from '@testing-library/react'
import { JevAnswers } from './JevAnswers'

test('lists every answer with its value', () => {
  render(
    <JevAnswers
      answers={{
        buyer_mood: { type: 'choice', choice: 'calm', probabilities: { calm: 0.85, annoyed: 0.15 } },
        final_offer: { type: 'noul', noul: 0.8 },
      }}
    />,
  )
  expect(screen.getByText('calm 85%')).toBeTruthy()
  expect(screen.getByText('yes 80%')).toBeTruthy()
})

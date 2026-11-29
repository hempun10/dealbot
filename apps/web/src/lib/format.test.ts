import { expect, test } from 'bun:test'
import { initials, label, matches, percent, rupees } from './format'

test('formats money, labels, percentages and initials', () => {
  expect(rupees(52000)).toBe('Rs 52,000')
  expect(rupees(null)).toBe('—')
  expect(label('reserve_and_alert')).toBe('reserve and alert')
  expect(percent(0.734)).toBe('73%')
  expect(initials('Ram Bahadur Thapa')).toBe('RB')
  expect(initials(null)).toBe('?')
})

test('search matches any field, ignoring case', () => {
  expect(matches('iph', 'Samsung', 'iPhone 13')).toBe(true)
  expect(matches('  ', 'anything')).toBe(true)
  expect(matches('pixel', 'iPhone 13', null)).toBe(false)
})

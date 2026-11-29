import { expect, test } from 'bun:test'
import { itemSchema } from '@/lib/schemas'

const valid = { model: 'iPhone 13', brand: '', storage: '', battery: '', condition: '', defects: '', caption: '', price: '52000', floor_price: '48000' }

test('accepts whole rupees with the floor at or under the price', () => {
  expect(itemSchema.safeParse(valid).success).toBe(true)
  expect(itemSchema.safeParse({ ...valid, floor_price: '' }).success).toBe(true)
})

test('rejects a floor above the price, a missing model and non-numbers', () => {
  const floor = itemSchema.safeParse({ ...valid, floor_price: '60000' })
  expect(floor.error?.issues[0]?.path).toEqual(['floor_price'])
  expect(itemSchema.safeParse({ ...valid, model: ' ' }).success).toBe(false)
  expect(itemSchema.safeParse({ ...valid, price: '52k' }).success).toBe(false)
})

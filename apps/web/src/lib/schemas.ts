import { z } from 'zod'

const rupeesField = z.string().trim().regex(/^\d+$/, 'Whole rupees, e.g. 52000')

export const itemSchema = z
  .object({
    model: z.string().trim().min(1, 'The model is required'),
    brand: z.string(),
    storage: z.string(),
    battery: z.string(),
    condition: z.string(),
    defects: z.string(),
    caption: z.string(),
    price: rupeesField.refine((v) => Number(v) > 0, 'More than 0'),
    floor_price: z.string().trim().regex(/^\d*$/, 'Whole rupees, or empty'),
  })
  .refine((v) => !v.floor_price || (Number(v.floor_price) > 0 && Number(v.floor_price) <= Number(v.price)), {
    message: 'Between 1 and the price',
    path: ['floor_price'],
  })

export const shopSchema = z.object({
  name: z.string().trim().min(1, 'The shop name is required'),
  location: z.string(),
  payment: z.string(),
  warranty: z.string(),
  bargain_pct: z.string().trim().regex(/^\d+(\.\d+)?$/, 'A number').refine((v) => Number(v) <= 50, '0 to 50'),
  hold_hours: z.string().trim().regex(/^\d+$/, 'Whole hours').refine((v) => Number(v) >= 1 && Number(v) <= 72, '1 to 72'),
  quiet_start: z.string().regex(/^([01]\d|2[0-3]):[0-5]\d$/, 'Like 22:00'),
  quiet_end: z.string().regex(/^([01]\d|2[0-3]):[0-5]\d$/, 'Like 08:00'),
})

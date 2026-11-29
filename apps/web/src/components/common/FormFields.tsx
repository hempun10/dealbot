import type { AnyFieldApi } from '@tanstack/react-form'
import type { ComponentProps } from 'react'
import { Field, FieldDescription, FieldError, FieldLabel } from '@/components/ui/field'
import { Input } from '@/components/ui/input'
import { Textarea } from '@/components/ui/textarea'

type Shared = { field: AnyFieldApi; label: string; description?: string }

function invalid(field: AnyFieldApi) {
  return field.state.meta.isTouched && !field.state.meta.isValid
}

/** A TanStack Form field as a shadcn Field with an Input. */
export function FormInput({ field, label, description, ...props }: Shared & Omit<ComponentProps<'input'>, 'value' | 'onChange'>) {
  const bad = invalid(field)
  return (
    <Field data-invalid={bad || undefined}>
      <FieldLabel htmlFor={field.name}>{label}</FieldLabel>
      <Input id={field.name} name={field.name} value={field.state.value} onBlur={field.handleBlur} onChange={(e) => field.handleChange(e.target.value)} aria-invalid={bad || undefined} {...props} />
      {description && <FieldDescription>{description}</FieldDescription>}
      {bad && <FieldError errors={field.state.meta.errors} />}
    </Field>
  )
}

/** A TanStack Form field as a shadcn Field with a Textarea. */
export function FormTextarea({ field, label, description, ...props }: Shared & Omit<ComponentProps<'textarea'>, 'value' | 'onChange'>) {
  const bad = invalid(field)
  return (
    <Field data-invalid={bad || undefined}>
      <FieldLabel htmlFor={field.name}>{label}</FieldLabel>
      <Textarea id={field.name} name={field.name} value={field.state.value} onBlur={field.handleBlur} onChange={(e) => field.handleChange(e.target.value)} aria-invalid={bad || undefined} {...props} />
      {description && <FieldDescription>{description}</FieldDescription>}
      {bad && <FieldError errors={field.state.meta.errors} />}
    </Field>
  )
}

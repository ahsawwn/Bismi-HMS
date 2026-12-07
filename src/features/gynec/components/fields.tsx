import { Controller, type Control, type FieldValues, type Path, type UseFormRegister } from "react-hook-form";

import { FieldError } from "@/shared/components/ui/form";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/shared/components/ui/select";
import { Textarea } from "@/shared/components/ui/textarea";
import { capitalise } from "../lib/labels";

const NONE = "__none";

interface Base<T extends FieldValues> {
  name: Path<T>;
  label: string;
  error?: string;
  hint?: string;
}

/** Label above, optional unit, error below — one field of a clinical form. */
export function NumberField<T extends FieldValues>({ register, name, label, unit, error, hint, step = "any" }:
  Base<T> & { register: UseFormRegister<T>; unit?: string; step?: string }) {
  const id = `gynec-${name}`;
  return (
    <div className="grid gap-1.5">
      <Label htmlFor={id}>{label}{unit && <span className="text-muted-foreground"> ({unit})</span>}</Label>
      <Input id={id} type="number" inputMode="decimal" step={step} className="tabular" aria-invalid={Boolean(error)} {...register(name)} />
      {hint && !error && <p className="text-xs text-muted-foreground">{hint}</p>}
      <FieldError message={error} />
    </div>
  );
}

export function TextField<T extends FieldValues>({ register, name, label, error, rows }:
  Base<T> & { register: UseFormRegister<T>; rows?: number }) {
  const id = `gynec-${name}`;
  return (
    <div className="grid gap-1.5">
      <Label htmlFor={id}>{label}</Label>
      {rows ? (
        <Textarea id={id} rows={rows} aria-invalid={Boolean(error)} {...register(name)} />
      ) : (
        <Input id={id} aria-invalid={Boolean(error)} {...register(name)} />
      )}
      <FieldError message={error} />
    </div>
  );
}

/** A select whose blank choice stores null. */
export function ChoiceField<T extends FieldValues>({ control, name, label, options, labels, error }:
  Base<T> & { control: Control<T>; options: readonly string[]; labels?: Record<string, string> }) {
  const id = `gynec-${name}`;
  return (
    <div className="grid gap-1.5">
      <Label htmlFor={id}>{label}</Label>
      <Controller
        control={control}
        name={name}
        render={({ field }) => (
          <Select value={(field.value as string | null) ?? NONE} onValueChange={(v) => field.onChange(v === NONE ? null : v)}>
            <SelectTrigger id={id} className="w-full"><SelectValue /></SelectTrigger>
            <SelectContent>
              <SelectItem value={NONE}>—</SelectItem>
              {options.map((option) => (
                <SelectItem key={option} value={option}>{labels?.[option] ?? capitalise(option)}</SelectItem>
              ))}
            </SelectContent>
          </Select>
        )}
      />
      <FieldError message={error} />
    </div>
  );
}

/** Form values as strings for number inputs; null shows blank. */
export const asInput = (value: number | null | undefined) => (value === null || value === undefined ? "" : String(value));

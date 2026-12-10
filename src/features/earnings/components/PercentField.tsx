import type { Control, FieldPath, FieldValues } from "react-hook-form";
import { Controller } from "react-hook-form";

import { FieldError, FormField, FormLabel } from "@/shared/components/ui/form";
import { Input } from "@/shared/components/ui/input";

/** A 0–100 share percent (two decimals at most). */
export function PercentField<T extends FieldValues>({
  control,
  name,
  label,
  id,
  disabled,
}: {
  control: Control<T>;
  name: FieldPath<T>;
  label: string;
  id: string;
  disabled?: boolean;
}) {
  return (
    <Controller
      control={control}
      name={name}
      render={({ field, fieldState }) => (
        <FormField>
          <FormLabel htmlFor={id}>{label}</FormLabel>
          <div className="relative">
            <Input
              id={id}
              type="number"
              inputMode="decimal"
              min={0}
              max={100}
              step={0.5}
              disabled={disabled}
              className="pr-8 tabular"
              value={Number.isFinite(field.value) ? field.value : ""}
              onChange={(event) => field.onChange(event.target.value === "" ? Number.NaN : Number(event.target.value))}
              onBlur={field.onBlur}
              aria-invalid={Boolean(fieldState.error)}
            />
            <span className="pointer-events-none absolute inset-y-0 right-3 flex items-center text-sm text-muted-foreground">%</span>
          </div>
          <FieldError message={fieldState.error?.message} />
        </FormField>
      )}
    />
  );
}

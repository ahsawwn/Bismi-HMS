import { Controller, type Control, type FieldPath, type FieldValues } from "react-hook-form";

import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { Textarea } from "@/shared/components/ui/textarea";
import { FieldError } from "@/shared/components/ui/form";

export { FieldError };

interface NullableFieldProps<T extends FieldValues> {
  control: Control<T>;
  name: FieldPath<T>;
  label: string;
  placeholder?: string;
  id: string;
}

export function NullableInput<T extends FieldValues>({
  control,
  name,
  label,
  placeholder,
  id,
}: NullableFieldProps<T>) {
  return (
    <div className="space-y-2">
      <Label htmlFor={id}>{label}</Label>
      <Controller
        control={control}
        name={name}
        render={({ field }) => (
          <Input
            id={id}
            placeholder={placeholder}
            value={field.value ?? ""}
            onChange={(event) => field.onChange(event.target.value || null)}
            onBlur={field.onBlur}
          />
        )}
      />
    </div>
  );
}

export function NullableTextarea<T extends FieldValues>({
  control,
  name,
  label,
  placeholder,
  id,
}: NullableFieldProps<T>) {
  return (
    <div className="space-y-2">
      <Label htmlFor={id}>{label}</Label>
      <Controller
        control={control}
        name={name}
        render={({ field }) => (
          <Textarea
            id={id}
            placeholder={placeholder}
            value={field.value ?? ""}
            onChange={(event) => field.onChange(event.target.value || null)}
            onBlur={field.onBlur}
          />
        )}
      />
    </div>
  );
}


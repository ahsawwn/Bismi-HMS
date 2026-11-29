import { Controller, type Control, type FieldPath, type FieldValues } from "react-hook-form";

import { DatePicker } from "@/shared/components/ui/date-picker";

type PickerProps = Omit<React.ComponentProps<typeof DatePicker>, "value" | "onChange" | "aria-invalid">;

/**
 * react-hook-form binding for `DatePicker`. `empty` is what a cleared field
 * stores: `null` for nullable columns, `undefined` for optional filters, or
 * `""` for required strings (so Zod reports "required").
 */
export function ControlledDatePicker<T extends FieldValues>({
  control,
  name,
  empty = null,
  ...props
}: PickerProps & {
  control: Control<T>;
  name: FieldPath<T>;
  empty?: null | undefined | "";
}) {
  return (
    <Controller
      control={control}
      name={name}
      render={({ field, fieldState }) => (
        <DatePicker
          {...props}
          value={typeof field.value === "string" && field.value ? field.value : null}
          onChange={(value) => field.onChange(value ?? empty)}
          aria-invalid={Boolean(fieldState.error)}
        />
      )}
    />
  );
}

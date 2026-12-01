import { Controller, type UseFormReturn } from "react-hook-form";

import { Checkbox } from "@/shared/components/ui/checkbox";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import type { FinanceFormValues } from "../schemas/financeSchema";
import { SettingsField } from "./SettingsField";

type Form = UseFormReturn<FinanceFormValues>;
type ToggleName = "raastEnabled" | "jazzcashEnabled" | "easypaisaEnabled" | "requireReference";
type TextName = Exclude<keyof FinanceFormValues, ToggleName>;

export function FinanceField({
  form, name, label, max,
}: {
  form: Form;
  name: TextName;
  label: string;
  max: number;
}) {
  return (
    <SettingsField id={name} label={label} error={form.formState.errors[name]?.message}>
      <Input id={name} maxLength={max} {...form.register(name)} />
    </SettingsField>
  );
}

export function FinanceToggle({ form, name, label }: { form: Form; name: ToggleName; label: string }) {
  return (
    <Controller
      control={form.control}
      name={name}
      render={({ field }) => (
        <Label className="flex items-center gap-2 text-sm font-normal">
          <Checkbox
            checked={field.value}
            onCheckedChange={(checked) => field.onChange(checked === true)}
          />
          {label}
        </Label>
      )}
    />
  );
}

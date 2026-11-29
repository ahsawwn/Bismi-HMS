import { Controller, type Control } from "react-hook-form";

import { Checkbox } from "@/shared/components/ui/checkbox";
import { Label } from "@/shared/components/ui/label";
import type { PrintingFormValues } from "../schemas/settingsSchema";

type ToggleName = Extract<
  keyof PrintingFormValues,
  "autoTokenSlip" | "autoInvoiceReceipt" | "thermalLogoEnabled" | "displayShowFullName"
>;

/** Consistent boolean settings row built from the shared shadcn checkbox. */
export function SettingToggle({
  control,
  name,
  label,
}: {
  control: Control<PrintingFormValues>;
  name: ToggleName;
  label: string;
}) {
  return (
    <Controller
      control={control}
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

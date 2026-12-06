import { Controller, useWatch, type UseFormReturn } from "react-hook-form";

import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import {
  Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
} from "@/shared/components/ui/select";
import type { PrintingFormValues, SettingsMap } from "../schemas/settingsSchema";
import { SettingToggle } from "./SettingToggle";
import { ThermalReceiptPreview } from "./ThermalReceiptPreview";
import { FormMessage } from "@/shared/components/ui/form";

interface Props {
  form: UseFormReturn<PrintingFormValues>;
  settings: SettingsMap;
}

export function ThermalReceiptSettings({ form, settings }: Props) {
  const values = useWatch({ control: form.control }) as PrintingFormValues;

  return (
    <div className="space-y-4 rounded-lg border p-4">
      <div>
        <h3 className="text-sm font-medium">80mm receipt layout</h3>
        <p className="text-xs text-muted-foreground">
          These choices apply to every raw ESC/POS token and invoice. The hospital name,
          address and phone come from Hospital details.
        </p>
      </div>
      <div className="grid gap-4 md:grid-cols-2">
        <div className="space-y-1.5">
          <Label htmlFor="thermal-printer">Thermal printer name</Label>
          <Input id="thermal-printer" {...form.register("thermalPrinterName")} />
          <p className="text-xs text-muted-foreground">
            Exact Windows/CUPS name. Leave blank to use the default printer.
          </p>
        </div>
        <SettingToggle
          control={form.control}
          name="thermalLogoEnabled"
          label="Print the dithered hospital logo"
        />
        <div className="space-y-1.5">
          <Label htmlFor="hospital-font">Hospital name font</Label>
          <Controller
            control={form.control}
            name="thermalHospitalFont"
            render={({ field }) => (
              <Select value={field.value} onValueChange={field.onChange}>
                <SelectTrigger id="hospital-font"><SelectValue /></SelectTrigger>
                <SelectContent>
                  <SelectItem value="regular">Regular</SelectItem>
                  <SelectItem value="bold">Bold (recommended)</SelectItem>
                  <SelectItem value="double-height">Double height</SelectItem>
                </SelectContent>
              </Select>
            )}
          />
        </div>
        <div className="space-y-1.5">
          <Label htmlFor="paper-width">Thermal paper width</Label>
          <Controller
            control={form.control}
            name="thermalPaperWidth"
            render={({ field }) => (
              <Select value={field.value} onValueChange={field.onChange}>
                <SelectTrigger id="paper-width"><SelectValue /></SelectTrigger>
                <SelectContent>
                  <SelectItem value="80mm">80mm — 48 columns</SelectItem>
                  <SelectItem value="58mm">58mm — 32 columns</SelectItem>
                </SelectContent>
              </Select>
            )}
          />
        </div>
        <div className="space-y-1.5">
          <Label htmlFor="line-gap">Line gap (dots)</Label>
          <Input
            id="line-gap"
            type="number"
            min={0}
            max={8}
            {...form.register("thermalLineGapDots", { valueAsNumber: true })}
          />
          {form.formState.errors.thermalLineGapDots && (
            <FormMessage>
              {form.formState.errors.thermalLineGapDots.message}
            </FormMessage>
          )}
          <p className="text-xs text-muted-foreground">0 is tight; 4 gives a small readable gap.</p>
        </div>
        <div className="space-y-1.5">
          <Label htmlFor="thermal-footer">80mm receipt footer</Label>
          <Input id="thermal-footer" {...form.register("thermalFooterMessage")} />
          {form.formState.errors.thermalFooterMessage && (
            <FormMessage>
              {form.formState.errors.thermalFooterMessage.message}
            </FormMessage>
          )}
        </div>
      </div>
      <ThermalReceiptPreview values={values} settings={settings} />
    </div>
  );
}

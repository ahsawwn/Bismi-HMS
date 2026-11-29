import { useEffect } from "react";
import { zodResolver } from "@hookform/resolvers/zod";
import { Controller, useForm } from "react-hook-form";
import { Save } from "lucide-react";
import { toast } from "sonner";

import { Button } from "@/shared/components/ui/button";
import { Card, CardContent, CardHeader, CardTitle } from "@/shared/components/ui/card";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import {
  Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
} from "@/shared/components/ui/select";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { Textarea } from "@/shared/components/ui/textarea";
import { printingFormSchema, type PrintingFormValues } from "../schemas/settingsSchema";
import { useSettings, useUpdateSettings } from "../hooks/useSettings";
import { SettingToggle } from "./SettingToggle";

type Field = keyof PrintingFormValues;

const FIELDS: ReadonlyArray<{ key: string; field: Field; boolean?: boolean }> = [
  { key: "print.auto_token_slip", field: "autoTokenSlip", boolean: true },
  { key: "print.auto_invoice_receipt", field: "autoInvoiceReceipt", boolean: true },
  { key: "print.thermal_printer_name", field: "thermalPrinterName" },
  { key: "print.thermal_footer_message", field: "thermalFooterMessage" },
  { key: "print.invoice_format", field: "invoiceFormat" },
  { key: "queue.display_show_full_name", field: "displayShowFullName", boolean: true },
  { key: "queue.display_message", field: "displayMessage" },
];

function asBoolean(value: string | undefined): boolean {
  return value?.toLowerCase() === "true";
}

export function PrintingSettings() {
  const settings = useSettings();
  const update = useUpdateSettings();
  const form = useForm<PrintingFormValues>({
    resolver: zodResolver(printingFormSchema),
    defaultValues: {
      autoTokenSlip: false,
      autoInvoiceReceipt: false,
      thermalPrinterName: "",
      thermalFooterMessage: "Thank you for visiting!",
      invoiceFormat: "80mm",
      displayShowFullName: false,
      displayMessage: "",
    },
  });

  useEffect(() => {
    if (!settings.data) return;
    form.reset({
      autoTokenSlip: asBoolean(settings.data["print.auto_token_slip"]),
      autoInvoiceReceipt: asBoolean(settings.data["print.auto_invoice_receipt"]),
      thermalPrinterName: settings.data["print.thermal_printer_name"] ?? "",
      thermalFooterMessage:
        settings.data["print.thermal_footer_message"] ?? "Thank you for visiting!",
      invoiceFormat: settings.data["print.invoice_format"] === "half-a4" ? "half-a4" : "80mm",
      displayShowFullName: asBoolean(settings.data["queue.display_show_full_name"]),
      displayMessage: settings.data["queue.display_message"] ?? "",
    });
  }, [settings.data, form]);

  if (settings.isPending) return <Skeleton className="h-96 w-full" />;
  if (settings.isError) {
    return <p className="text-sm text-destructive">{settings.error.message}</p>;
  }

  const onSubmit = form.handleSubmit((values) => {
    const changed = FIELDS.filter(({ key, field, boolean }) => {
      const current = boolean
        ? asBoolean(settings.data?.[key])
        : (settings.data?.[key] ?? "");
      return current !== values[field];
    }).map(({ key, field, boolean }) => ({
      key,
      value: boolean ? String(values[field]) : String(values[field]),
    }));
    if (changed.length === 0) {
      toast.info("No printing changes to save");
      return;
    }
    update.mutate(changed, {
      onSuccess: () => toast.success("Printing settings saved"),
      onError: (error) => toast.error(error.message),
    });
  });

  return (
    <Card>
      <CardHeader>
        <CardTitle>Printing &amp; display</CardTitle>
      </CardHeader>
      <CardContent>
        <form onSubmit={onSubmit} className="space-y-5">
          <SettingToggle
            control={form.control}
            name="autoTokenSlip"
            label="Print token slip automatically after registration"
          />
          <SettingToggle
            control={form.control}
            name="autoInvoiceReceipt"
            label="Open invoice receipt automatically after completing a visit"
          />
          <div className="space-y-1.5">
            <Label htmlFor="thermal-printer">Thermal printer name</Label>
            <Input id="thermal-printer" {...form.register("thermalPrinterName")} />
            <p className="text-xs text-muted-foreground">
              Label only. 80mm token and invoice receipts are sent straight to the default
              printer as ESC/POS jobs with a dithered logo and crisp text — no print dialog and
              no PDF reader needed. Other PDFs still open for manual printing.
            </p>
          </div>
          <div className="space-y-1.5">
            <Label htmlFor="thermal-footer">80mm receipt footer</Label>
            <Input id="thermal-footer" {...form.register("thermalFooterMessage")} />
            {form.formState.errors.thermalFooterMessage && (
              <p className="mt-1.5 text-sm text-destructive">
                {form.formState.errors.thermalFooterMessage.message}
              </p>
            )}
          </div>
          <div className="space-y-1.5">
            <Label htmlFor="invoice-format">Default invoice paper</Label>
            <Controller
              control={form.control}
              name="invoiceFormat"
              render={({ field }) => (
                <Select value={field.value} onValueChange={field.onChange}>
                  <SelectTrigger id="invoice-format">
                    <SelectValue />
                  </SelectTrigger>
                  <SelectContent>
                    <SelectItem value="80mm">80mm thermal receipt</SelectItem>
                    <SelectItem value="half-a4">Half A4 invoice sheet</SelectItem>
                  </SelectContent>
                </Select>
              )}
            />
            <p className="text-xs text-muted-foreground">
              Billing staff can override this choice for each invoice.
            </p>
          </div>
          <div className="space-y-1.5">
            <Label htmlFor="display-message">Waiting-screen message</Label>
            <Textarea id="display-message" rows={2} {...form.register("displayMessage")} />
          </div>
          <SettingToggle
            control={form.control}
            name="displayShowFullName"
            label="Show full patient names on the waiting-screen display"
          />
          <Button type="submit" disabled={update.isPending || !form.formState.isDirty}>
            <Save /> {update.isPending ? "Saving…" : "Save printing settings"}
          </Button>
        </form>
      </CardContent>
    </Card>
  );
}

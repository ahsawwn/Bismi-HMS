import { useEffect } from "react";
import { zodResolver } from "@hookform/resolvers/zod";
import { useForm } from "react-hook-form";
import { Save } from "lucide-react";
import { toast } from "sonner";

import { Button } from "@/shared/components/ui/button";
import { Card, CardContent, CardHeader, CardTitle } from "@/shared/components/ui/card";
import { Label } from "@/shared/components/ui/label";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { Textarea } from "@/shared/components/ui/textarea";
import { printingFormSchema, type PrintingFormValues } from "../schemas/settingsSchema";
import { usePrinters, useSettings, useUpdateSettings } from "../hooks/useSettings";
import { PRINTING_DEFAULTS, printingChanges, printingFromSettings } from "./printingFields";
import { SettingToggle } from "./SettingToggle";
import { ThermalReceiptSettings } from "./ThermalReceiptSettings";
import { DocumentRoutingTable } from "./printer/DocumentRoutingTable";
import { PrinterPickerSection } from "./printer/PrinterPickerSection";

export function PrintingSettings() {
  const settings = useSettings();
  const update = useUpdateSettings();
  const printers = usePrinters();
  const form = useForm<PrintingFormValues>({
    resolver: zodResolver(printingFormSchema),
    defaultValues: PRINTING_DEFAULTS,
  });

  useEffect(() => {
    if (!settings.data) return;
    form.reset(printingFromSettings(settings.data));
  }, [settings.data, form]);

  if (settings.isPending) return <Skeleton className="h-96 w-full" />;
  if (settings.isError) {
    return <p className="text-sm text-destructive">{settings.error.message}</p>;
  }

  const onSubmit = form.handleSubmit((values) => {
    // The routing table is the single source of truth for the invoice's
    // target; keep the legacy `print.invoice_format` default in step with it
    // so per-invoice overrides (`InvoiceDialog`) still start from the right
    // paper size.
    const resolved: PrintingFormValues = {
      ...values,
      invoiceFormat: values.routing.invoice === "desk" ? "half-a4" : "80mm",
    };
    const changed = printingChanges(settings.data ?? {}, resolved);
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

          <div id="thermal-printer-section">
            <PrinterPickerSection
              form={form}
              field="thermalPrinterName"
              target="thermal"
              title="Thermal printer (80mm)"
              description="Used for tokens, receipts, IV slips and other 80mm slips."
              printers={printers.data}
              isPending={printers.isPending}
              isError={printers.isError}
              onRefresh={() => void printers.refetch()}
            />
          </div>

          <PrinterPickerSection
            form={form}
            field="deskPrinterName"
            target="desk"
            title="A4 printer"
            description="Used for prescriptions, lab reports and report packets."
            printers={printers.data}
            isPending={printers.isPending}
            isError={printers.isError}
            onRefresh={() => void printers.refetch()}
          />

          <DocumentRoutingTable form={form} printers={printers.data} />

          <ThermalReceiptSettings form={form} settings={settings.data ?? {}} />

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

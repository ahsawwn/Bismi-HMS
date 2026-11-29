import { useEffect } from "react";
import { zodResolver } from "@hookform/resolvers/zod";
import { Controller, useForm } from "react-hook-form";
import { Save } from "lucide-react";
import { toast } from "sonner";

import { Button } from "@/shared/components/ui/button";
import { Card, CardContent, CardHeader, CardTitle } from "@/shared/components/ui/card";
import { Label } from "@/shared/components/ui/label";
import {
  Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
} from "@/shared/components/ui/select";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { Textarea } from "@/shared/components/ui/textarea";
import { printingFormSchema, type PrintingFormValues } from "../schemas/settingsSchema";
import { useSettings, useUpdateSettings } from "../hooks/useSettings";
import { PRINTING_DEFAULTS, printingChanges, printingFromSettings } from "./printingFields";
import { SettingToggle } from "./SettingToggle";
import { ThermalReceiptSettings } from "./ThermalReceiptSettings";

export function PrintingSettings() {
  const settings = useSettings();
  const update = useUpdateSettings();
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
    const changed = printingChanges(settings.data ?? {}, values);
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
          <ThermalReceiptSettings form={form} settings={settings.data ?? {}} />
          <div className="space-y-1.5">
            <Label htmlFor="invoice-format">Default invoice paper</Label>
            <Controller
              control={form.control}
              name="invoiceFormat"
              render={({ field }) => (
                <Select value={field.value} onValueChange={field.onChange}>
                  <SelectTrigger id="invoice-format"><SelectValue /></SelectTrigger>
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

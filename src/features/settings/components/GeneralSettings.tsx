import { useEffect } from "react";
import { zodResolver } from "@hookform/resolvers/zod";
import { Save } from "lucide-react";
import { useForm } from "react-hook-form";
import { toast } from "sonner";

import { Button } from "@/shared/components/ui/button";
import { Card, CardContent, CardHeader, CardTitle } from "@/shared/components/ui/card";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { Textarea } from "@/shared/components/ui/textarea";
import { settingsFormSchema, type SettingsFormValues } from "../schemas/settingsSchema";
import { useSettings, useUpdateSettings } from "../hooks/useSettings";

const fields: Array<{ key: string; field: keyof SettingsFormValues }> = [
  { key: "hospital.name", field: "hospitalName" },
  { key: "hospital.address", field: "hospitalAddress" },
  { key: "hospital.phone", field: "hospitalPhone" },
  { key: "hospital.reg_no", field: "regNo" },
  { key: "hospital.gst_no", field: "gstNo" },
  { key: "invoice.prefix", field: "invoicePrefix" },
];

export function GeneralSettings() {
  const settings = useSettings();
  const update = useUpdateSettings();
  const form = useForm<SettingsFormValues>({
    resolver: zodResolver(settingsFormSchema),
    defaultValues: {
      hospitalName: "",
      hospitalAddress: "",
      hospitalPhone: "",
      regNo: "",
      gstNo: "",
      invoicePrefix: "BCH",
    },
  });

  useEffect(() => {
    if (!settings.data) return;
    form.reset({
      hospitalName: settings.data["hospital.name"] ?? "",
      hospitalAddress: settings.data["hospital.address"] ?? "",
      hospitalPhone: settings.data["hospital.phone"] ?? "",
      regNo: settings.data["hospital.reg_no"] ?? "",
      gstNo: settings.data["hospital.gst_no"] ?? "",
      invoicePrefix: settings.data["invoice.prefix"] ?? "BCH",
    });
  }, [settings.data, form]);

  if (settings.isPending) return <Skeleton className="h-80 w-full" />;
  if (settings.isError) {
    return <p className="text-sm text-destructive">{settings.error.message}</p>;
  }

  const onSubmit = form.handleSubmit((values) => {
    const changed = fields
      .filter(({ key, field }) => (settings.data?.[key] ?? "") !== values[field])
      .map(({ key, field }) => ({
        key,
        value: key === "invoice.prefix" ? values[field].toUpperCase() : values[field],
      }));
    if (changed.length === 0) {
      toast.info("No changes to save");
      return;
    }
    update.mutate(changed, {
      onSuccess: () => toast.success("Settings saved"),
      onError: (error) => toast.error(error.message),
    });
  });

  return (
    <Card>
      <CardHeader>
        <CardTitle>Hospital details</CardTitle>
      </CardHeader>
      <CardContent>
        <form onSubmit={onSubmit} className="space-y-4">
          <div className="space-y-2">
            <Label htmlFor="hospital-name">Hospital name</Label>
            <Input id="hospital-name" {...form.register("hospitalName")} />
            {form.formState.errors.hospitalName && (
              <p className="mt-1.5 text-sm text-destructive">{form.formState.errors.hospitalName.message}</p>
            )}
          </div>
          <div className="space-y-2">
            <Label htmlFor="hospital-address">Address</Label>
            <Textarea id="hospital-address" rows={2} {...form.register("hospitalAddress")} />
          </div>
          <div className="grid gap-4 sm:grid-cols-2">
            <div className="space-y-2">
              <Label htmlFor="hospital-phone">Phone</Label>
              <Input id="hospital-phone" {...form.register("hospitalPhone")} />
            </div>
            <div className="space-y-2">
              <Label htmlFor="invoice-prefix">Invoice prefix</Label>
              <Input id="invoice-prefix" {...form.register("invoicePrefix")} />
              {form.formState.errors.invoicePrefix && (
                <p className="mt-1.5 text-sm text-destructive">{form.formState.errors.invoicePrefix.message}</p>
              )}
            </div>
            <div className="space-y-2">
              <Label htmlFor="reg-no">Registration no.</Label>
              <Input id="reg-no" {...form.register("regNo")} />
            </div>
            <div className="space-y-2">
              <Label htmlFor="gst-no">GST / tax no.</Label>
              <Input id="gst-no" {...form.register("gstNo")} />
            </div>
          </div>
          <p className="text-xs text-muted-foreground">
            Currency is PKR. Amounts are stored as integer paisa and printed as rupees.
          </p>
          <Button type="submit" disabled={update.isPending || !form.formState.isDirty}>
            <Save /> {update.isPending ? "Saving…" : "Save settings"}
          </Button>
        </form>
      </CardContent>
    </Card>
  );
}

import type { UseFormReturn } from "react-hook-form";

import { Card, CardContent, CardHeader, CardTitle } from "@/shared/components/ui/card";
import { Input } from "@/shared/components/ui/input";
import { Textarea } from "@/shared/components/ui/textarea";
import type { SettingsFormValues } from "../schemas/settingsSchema";
import { SettingsField } from "./SettingsField";

export function HospitalIdentityCard({ form }: { form: UseFormReturn<SettingsFormValues> }) {
  const errors = form.formState.errors;
  return (
    <Card>
      <CardHeader><CardTitle>Identity</CardTitle></CardHeader>
      <CardContent className="grid gap-4 sm:grid-cols-2">
        <SettingsField id="hospital-name" label="Hospital name" error={errors.hospitalName?.message}>
          <Input id="hospital-name" {...form.register("hospitalName")} />
        </SettingsField>
        <SettingsField id="hospital-phone" label="Phone">
          <Input id="hospital-phone" {...form.register("hospitalPhone")} />
        </SettingsField>
        <SettingsField id="hospital-alt-phone" label="Secondary phone">
          <Input id="hospital-alt-phone" {...form.register("altPhone")} />
        </SettingsField>
        <SettingsField id="hospital-email" label="Email" error={errors.email?.message}>
          <Input id="hospital-email" type="email" {...form.register("email")} />
        </SettingsField>
        <SettingsField id="hospital-website" label="Website">
          <Input id="hospital-website" {...form.register("website")} />
        </SettingsField>
        <SettingsField id="invoice-prefix" label="Invoice prefix" error={errors.invoicePrefix?.message}>
          <Input id="invoice-prefix" {...form.register("invoicePrefix")} />
        </SettingsField>
        <div className="sm:col-span-2">
          <SettingsField id="hospital-address" label="Address">
            <Textarea id="hospital-address" rows={2} {...form.register("hospitalAddress")} />
          </SettingsField>
        </div>
        <SettingsField id="hospital-reg" label="Registration no.">
          <Input id="hospital-reg" {...form.register("regNo")} />
        </SettingsField>
        <SettingsField id="hospital-gst" label="GST / NTN no.">
          <Input id="hospital-gst" {...form.register("gstNo")} />
        </SettingsField>
      </CardContent>
    </Card>
  );
}

import { useEffect } from "react";
import { zodResolver } from "@hookform/resolvers/zod";
import { Controller, useForm } from "react-hook-form";
import { toast } from "sonner";

import { NightItemsCard } from "@/features/pharmacy/night/components/NightItemsCard";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/shared/components/ui/card";
import { Checkbox } from "@/shared/components/ui/checkbox";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { nightPharmacySchema, type NightPharmacyFormValues } from "../schemas/settingsSchema";
import { useSettings, useUpdateSettings } from "../hooks/useSettings";
import { SettingsField } from "./SettingsField";
import { StickySaveBar } from "./StickySaveBar";

const KEYS = {
  openTime: "night_pharmacy.open_time",
  closeTime: "night_pharmacy.close_time",
  autoOpen: "night_pharmacy.auto_open_enabled",
  autoClose: "night_pharmacy.auto_close_enabled",
} as const;

function fromSettings(data: Record<string, string>): NightPharmacyFormValues {
  return {
    openTime: data[KEYS.openTime] ?? "23:00",
    closeTime: data[KEYS.closeTime] ?? "08:00",
    autoOpen: (data[KEYS.autoOpen] ?? "true") !== "false",
    autoClose: (data[KEYS.autoClose] ?? "true") !== "false",
  };
}

/** Night hours and the night list. The cycle itself is run from /pharmacy/night. */
export function NightPharmacySettingsTab() {
  const settings = useSettings();
  const update = useUpdateSettings();
  const form = useForm<NightPharmacyFormValues>({
    resolver: zodResolver(nightPharmacySchema),
    mode: "onBlur",
    defaultValues: { openTime: "23:00", closeTime: "08:00", autoOpen: true, autoClose: true },
  });

  useEffect(() => {
    if (settings.data) form.reset(fromSettings(settings.data));
  }, [settings.data, form]);

  function onSubmit(values: NightPharmacyFormValues) {
    update.mutate(
      [
        { key: KEYS.openTime, value: values.openTime },
        { key: KEYS.closeTime, value: values.closeTime },
        { key: KEYS.autoOpen, value: String(values.autoOpen) },
        { key: KEYS.autoClose, value: String(values.autoClose) },
      ],
      {
        onSuccess: () => {
          form.reset(values);
          toast.success("Night pharmacy hours saved");
        },
        onError: (error) => toast.error(error.message),
      },
    );
  }

  if (settings.isPending) return <Skeleton className="h-96 w-full rounded-lg" />;
  if (settings.isError) return <p className="text-sm text-destructive">{settings.error.message}</p>;
  const errors = form.formState.errors;

  return (
    <div className="space-y-4">
      <form onSubmit={form.handleSubmit(onSubmit)}>
        <Card>
          <CardHeader>
            <CardTitle>Night hours</CardTitle>
            <CardDescription>
              The cycle opens at the opening time (stock moves from the main pharmacy) and closes at the closing
              time (unused stock goes back). Staff can open or close within 30 minutes of these times.
            </CardDescription>
          </CardHeader>
          <CardContent className="grid gap-4 sm:grid-cols-2">
            <SettingsField id="night-open" label="Opens at" error={errors.openTime?.message}>
              <Input id="night-open" type="time" className="tabular w-32" {...form.register("openTime")} />
            </SettingsField>
            <SettingsField id="night-close" label="Closes at (next morning)" error={errors.closeTime?.message}>
              <Input id="night-close" type="time" className="tabular w-32" {...form.register("closeTime")} />
            </SettingsField>
            {(["autoOpen", "autoClose"] as const).map((name) => (
              <Controller key={name} control={form.control} name={name} render={({ field }) => (
                <div className="flex items-center gap-2">
                  <Checkbox id={`night-${name}`} checked={field.value} onCheckedChange={(c) => field.onChange(c === true)} />
                  <Label htmlFor={`night-${name}`}>
                    {name === "autoOpen" ? "Open automatically" : "Close automatically"}
                  </Label>
                </div>
              )} />
            ))}
          </CardContent>
        </Card>
        <StickySaveBar
          dirty={form.formState.isDirty}
          saving={update.isPending}
          onSave={() => void form.handleSubmit(onSubmit)()}
          onReset={() => form.reset()}
        />
      </form>
      <NightItemsCard />
    </div>
  );
}

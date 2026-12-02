import { useEffect } from "react";
import { useForm } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { toast } from "sonner";
import { z } from "zod";

import { useSeedTrolleyItems } from "@/features/pharmacy/trolley/hooks/useTrolley";
import { Button } from "@/shared/components/ui/button";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/shared/components/ui/card";
import { Input } from "@/shared/components/ui/input";
import { useSettings, useUpdateSettings } from "../hooks/useSettings";
import { SettingsField } from "./SettingsField";
import { StickySaveBar } from "./StickySaveBar";

const WARNING_KEY = "trolley.expiry_warning_days";
const CRITICAL_KEY = "trolley.expiry_critical_days";
const days = z.number({ error: "Enter a number of days" }).int().min(1, "At least 1 day").max(730, "At most 730 days");
const schema = z
  .object({ warning: days, critical: days })
  .refine((v) => v.critical <= v.warning, { path: ["critical"], message: "Must not exceed the warning window" });
type Values = z.infer<typeof schema>;
const toNumber = (value: unknown) => (value === "" || value == null ? Number.NaN : Number(value));

/** Expiry windows for the emergency trolley, plus the standard crash-cart list. */
export function TrolleySettingsCard() {
  const settings = useSettings();
  const update = useUpdateSettings();
  const seed = useSeedTrolleyItems();
  const form = useForm<Values>({ resolver: zodResolver(schema), defaultValues: { warning: 90, critical: 30 } });
  const errors = form.formState.errors;

  useEffect(() => {
    if (!settings.data) return;
    form.reset({
      warning: Number(settings.data[WARNING_KEY] ?? 90),
      critical: Number(settings.data[CRITICAL_KEY] ?? 30),
    });
  }, [settings.data, form]);

  function onSubmit(values: Values) {
    update.mutate(
      [
        { key: WARNING_KEY, value: String(values.warning) },
        { key: CRITICAL_KEY, value: String(values.critical) },
      ],
      {
        onSuccess: () => {
          form.reset(values);
          toast.success("Trolley settings saved");
        },
        onError: (error) => toast.error(error.message),
      },
    );
  }

  function seedItems() {
    seed.mutate(undefined, {
      onSuccess: (added) =>
        toast.success(added > 0 ? `Added ${added} trolley items` : "All common items are already on the list"),
      onError: (error) => toast.error(error.message),
    });
  }

  return (
    <form onSubmit={form.handleSubmit(onSubmit)}>
      <Card>
        <CardHeader>
          <CardTitle>Emergency trolley</CardTitle>
          <CardDescription>
            Batches show as expiring inside the warning window and urgent inside the critical one.
          </CardDescription>
        </CardHeader>
        <CardContent className="space-y-4">
          <div className="grid gap-4 sm:grid-cols-2">
            <SettingsField id="trolley-warning" label="Expiry warning (days)" error={errors.warning?.message}>
              <Input id="trolley-warning" type="number" min={1} className="tabular"
                {...form.register("warning", { setValueAs: toNumber })} />
            </SettingsField>
            <SettingsField id="trolley-critical" label="Expiry critical (days)" error={errors.critical?.message}>
              <Input id="trolley-critical" type="number" min={1} className="tabular"
                {...form.register("critical", { setValueAs: toNumber })} />
            </SettingsField>
          </div>
          <div className="flex flex-wrap items-center justify-between gap-2 rounded-md border p-3">
            <p className="text-sm text-muted-foreground">
              Adds the 12 standard crash-cart drugs (adrenaline, atropine, dextrose…) with minimum and par
              levels. Items already listed are skipped.
            </p>
            <Button type="button" variant="outline" size="sm" onClick={seedItems} loading={seed.isPending}>
              Seed common trolley items
            </Button>
          </div>
        </CardContent>
      </Card>
      <StickySaveBar
        dirty={form.formState.isDirty}
        saving={update.isPending}
        onSave={() => void form.handleSubmit(onSubmit)()}
        onReset={() => form.reset()}
      />
    </form>
  );
}

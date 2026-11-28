import { useEffect } from "react";
import { zodResolver } from "@hookform/resolvers/zod";
import { useForm } from "react-hook-form";
import { toast } from "sonner";

import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/shared/components/ui/card";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { Textarea } from "@/shared/components/ui/textarea";
import { ivCatalogFormSchema, type IvCatalogFormValues } from "../schemas/settingsSchema";
import { useSettings, useUpdateSettings } from "../hooks/useSettings";
import { SettingsField } from "./SettingsField";
import { StickySaveBar } from "./StickySaveBar";

export function IvCatalogSettingsTab() {
  const settings = useSettings();
  const update = useUpdateSettings();
  const form = useForm<IvCatalogFormValues>({
    resolver: zodResolver(ivCatalogFormSchema),
    mode: "onBlur",
    defaultValues: { fluids: "", additives: "" },
  });

  useEffect(() => {
    if (!settings.data) return;
    form.reset({
      fluids: settings.data["iv.catalog_fluids"] ?? "",
      additives: settings.data["iv.catalog_additives"] ?? "",
    });
  }, [settings.data, form]);

  if (settings.isPending) return <Skeleton className="h-64 w-full rounded-lg" />;
  if (settings.isError) return <p className="text-sm text-destructive">{settings.error.message}</p>;

  function onSubmit(values: IvCatalogFormValues) {
    const entries = [
      { key: "iv.catalog_fluids", value: values.fluids },
      { key: "iv.catalog_additives", value: values.additives },
    ].filter((entry) => (settings.data?.[entry.key] ?? "") !== entry.value);
    if (entries.length === 0) {
      toast.info("No changes to save");
      return;
    }
    update.mutate(entries, {
      onSuccess: () => {
        form.reset(values);
        toast.success("IV catalog saved");
      },
      onError: (error) => toast.error(error.message),
    });
  }

  return (
    <form onSubmit={form.handleSubmit(onSubmit)} className="space-y-4">
      <Card>
        <CardHeader>
          <CardTitle>IV catalog</CardTitle>
          <CardDescription>Reference lists shown while recording IV medication. Enter one item per line.</CardDescription>
        </CardHeader>
        <CardContent className="grid gap-4 sm:grid-cols-2">
          <SettingsField id="iv-fluids" label="IV fluids" error={form.formState.errors.fluids?.message}>
            <Textarea id="iv-fluids" rows={6} {...form.register("fluids")} />
          </SettingsField>
          <SettingsField id="iv-additives" label="Additives" error={form.formState.errors.additives?.message}>
            <Textarea id="iv-additives" rows={6} {...form.register("additives")} />
          </SettingsField>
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

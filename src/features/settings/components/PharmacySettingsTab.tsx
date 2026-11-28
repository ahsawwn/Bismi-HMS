import { useEffect, useState } from "react";
import { zodResolver } from "@hookform/resolvers/zod";
import { useForm } from "react-hook-form";
import { toast } from "sonner";

import { DataTable } from "@/shared/components/data-table/DataTable";
import { PharmacyItemDialog } from "@/features/pharmacy/components/PharmacyItemDialog";
import { pharmacyItemColumns } from "@/features/pharmacy/components/pharmacy-columns";
import { usePharmacyItems } from "@/features/pharmacy/hooks/usePharmacy";
import type { PharmacyItem } from "@/features/pharmacy/schemas/pharmacySchema";
import { Button } from "@/shared/components/ui/button";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/shared/components/ui/card";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/shared/components/ui/tabs";
import { Textarea } from "@/shared/components/ui/textarea";
import { nightPharmacySchema, type NightPharmacyFormValues } from "../schemas/settingsSchema";
import { useSettings, useUpdateSettings } from "../hooks/useSettings";
import { SettingsField } from "./SettingsField";
import { StickySaveBar } from "./StickySaveBar";

export function PharmacySettingsTab() {
  const items = usePharmacyItems();
  const settings = useSettings();
  const update = useUpdateSettings();
  const [editingItem, setEditingItem] = useState<PharmacyItem | null>(null);
  const form = useForm<NightPharmacyFormValues>({
    resolver: zodResolver(nightPharmacySchema),
    mode: "onBlur",
    defaultValues: { defaults: "" },
  });

  useEffect(() => {
    if (!settings.data) return;
    form.reset({ defaults: settings.data["pharmacy.night_defaults"] ?? "" });
  }, [settings.data, form]);

  function copyFromMain() {
    const lines = (items.data ?? []).map(
      (item) => `${item.name}: ${item.reorderLevel}${item.unit ? ` ${item.unit}` : ""}`,
    );
    form.setValue("defaults", lines.join("\n"), { shouldDirty: true });
  }

  function onSubmit(values: NightPharmacyFormValues) {
    if ((settings.data?.["pharmacy.night_defaults"] ?? "") === values.defaults) {
      toast.info("No changes to save");
      return;
    }
    update.mutate([{ key: "pharmacy.night_defaults", value: values.defaults }], {
      onSuccess: () => {
        form.reset(values);
        toast.success("Night pharmacy defaults saved");
      },
      onError: (error) => toast.error(error.message),
    });
  }

  if (settings.isPending) return <Skeleton className="h-96 w-full rounded-lg" />;
  if (settings.isError) return <p className="text-sm text-destructive">{settings.error.message}</p>;

  return (
    <Tabs defaultValue="main" className="space-y-4">
      <TabsList>
        <TabsTrigger value="main">Main pharmacy</TabsTrigger>
        <TabsTrigger value="night">Night pharmacy</TabsTrigger>
      </TabsList>
      <TabsContent value="main" className="space-y-4">
        <div className="flex justify-end"><PharmacyItemDialog /></div>
        <DataTable
          columns={pharmacyItemColumns(true, setEditingItem)}
          data={items.data ?? []}
          isLoading={items.isPending}
          searchKey="name"
          searchPlaceholder="Search items…"
        />
        {editingItem && (
          <PharmacyItemDialog
            key={editingItem.id}
            item={editingItem}
            open
            onOpenChange={(next) => { if (!next) setEditingItem(null); }}
          />
        )}
      </TabsContent>
      <TabsContent value="night">
        <form onSubmit={form.handleSubmit(onSubmit)} className="space-y-4">
          <Card>
            <CardHeader>
              <CardTitle>Night stock defaults</CardTitle>
              <CardDescription>One item per line. Use the bulk action to seed from the main catalog.</CardDescription>
            </CardHeader>
            <CardContent className="space-y-3">
              <div className="flex justify-end">
                <Button type="button" variant="outline" size="sm" onClick={copyFromMain}>
                  Set default from main pharmacy
                </Button>
              </div>
              <SettingsField id="night-defaults" label="Defaults" error={form.formState.errors.defaults?.message}>
                <Textarea id="night-defaults" rows={10} {...form.register("defaults")} />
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
      </TabsContent>
    </Tabs>
  );
}

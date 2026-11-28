import { useEffect, useState } from "react";
import { zodResolver } from "@hookform/resolvers/zod";
import { useForm } from "react-hook-form";
import { toast } from "sonner";

import { Skeleton } from "@/shared/components/ui/skeleton";
import { settingsFormSchema, type SettingsFormValues } from "../schemas/settingsSchema";
import { useSettings, useUpdateSettings } from "../hooks/useSettings";
import { HospitalBrandCard } from "./HospitalBrandCard";
import { HospitalIdentityCard } from "./HospitalIdentityCard";
import { StickySaveBar } from "./StickySaveBar";

const FIELDS: ReadonlyArray<{ key: string; field: keyof SettingsFormValues }> = [
  { key: "hospital.name", field: "hospitalName" },
  { key: "hospital.address", field: "hospitalAddress" },
  { key: "hospital.phone", field: "hospitalPhone" },
  { key: "hospital.alt_phone", field: "altPhone" },
  { key: "hospital.email", field: "email" },
  { key: "hospital.website", field: "website" },
  { key: "hospital.reg_no", field: "regNo" },
  { key: "hospital.gst_no", field: "gstNo" },
  { key: "hospital.logo_path", field: "logoPath" },
  { key: "hospital.brand_color", field: "brandColor" },
  { key: "hospital.timezone", field: "timeZone" },
  { key: "hospital.business_cutover", field: "businessCutover" },
  { key: "invoice.prefix", field: "invoicePrefix" },
];

const DEFAULTS: SettingsFormValues = {
  hospitalName: "",
  hospitalAddress: "",
  hospitalPhone: "",
  altPhone: "",
  email: "",
  website: "",
  regNo: "",
  gstNo: "",
  logoPath: "",
  brandColor: "#0d9488",
  timeZone: "Asia/Karachi",
  businessCutover: "00:00",
  invoicePrefix: "BCH",
};

export function HospitalSettingsTab() {
  const settings = useSettings();
  const update = useUpdateSettings();
  const [logoPreview, setLogoPreview] = useState<string | null>(null);
  const form = useForm<SettingsFormValues>({
    resolver: zodResolver(settingsFormSchema),
    mode: "onBlur",
    defaultValues: DEFAULTS,
  });

  useEffect(() => {
    if (!settings.data) return;
    form.reset({
      hospitalName: settings.data["hospital.name"] ?? DEFAULTS.hospitalName,
      hospitalAddress: settings.data["hospital.address"] ?? "",
      hospitalPhone: settings.data["hospital.phone"] ?? "",
      altPhone: settings.data["hospital.alt_phone"] ?? "",
      email: settings.data["hospital.email"] ?? "",
      website: settings.data["hospital.website"] ?? "",
      regNo: settings.data["hospital.reg_no"] ?? "",
      gstNo: settings.data["hospital.gst_no"] ?? "",
      logoPath: settings.data["hospital.logo_path"] ?? "",
      brandColor: settings.data["hospital.brand_color"] ?? DEFAULTS.brandColor,
      timeZone: settings.data["hospital.timezone"] ?? DEFAULTS.timeZone,
      businessCutover: settings.data["hospital.business_cutover"] ?? DEFAULTS.businessCutover,
      invoicePrefix: settings.data["invoice.prefix"] ?? DEFAULTS.invoicePrefix,
    });
  }, [settings.data, form]);

  useEffect(() => () => {
    if (logoPreview) URL.revokeObjectURL(logoPreview);
  }, [logoPreview]);

  if (settings.isPending) return <Skeleton className="h-96 w-full rounded-lg" />;
  if (settings.isError) return <p className="text-sm text-destructive">{settings.error.message}</p>;

  function onSubmit(values: SettingsFormValues) {
    const changed = FIELDS.filter(({ key, field }) => (settings.data?.[key] ?? "") !== values[field])
      .map(({ key, field }) => ({
        key,
        value: key === "invoice.prefix" ? values[field].toUpperCase() : values[field],
      }));
    if (changed.length === 0) {
      toast.info("No changes to save");
      return;
    }
    update.mutate(changed, {
      onSuccess: () => {
        form.reset(values);
        toast.success("Hospital settings saved");
      },
      onError: (error) => toast.error(error.message),
    });
  }

  function handleLogo(file: File | undefined) {
    if (!file) return;
    form.setValue("logoPath", file.name, { shouldDirty: true });
    setLogoPreview(URL.createObjectURL(file));
  }

  function removeLogo() {
    form.setValue("logoPath", "", { shouldDirty: true });
    setLogoPreview(null);
  }

  return (
    <form onSubmit={form.handleSubmit(onSubmit)} className="space-y-4">
      <HospitalIdentityCard form={form} />
      <HospitalBrandCard
        form={form}
        logoPreview={logoPreview}
        onLogo={handleLogo}
        onRemoveLogo={removeLogo}
      />
      <StickySaveBar
        dirty={form.formState.isDirty}
        saving={update.isPending}
        onSave={() => void form.handleSubmit(onSubmit)()}
        onReset={() => form.reset()}
      />
    </form>
  );
}

import type { UseFormReturn } from "react-hook-form";

import { Button } from "@/shared/components/ui/button";
import { Card, CardContent, CardHeader, CardTitle } from "@/shared/components/ui/card";
import { Input } from "@/shared/components/ui/input";
import type { SettingsFormValues } from "../schemas/settingsSchema";
import { SettingsField } from "./SettingsField";

export function HospitalBrandCard({
  form,
  logoPreview,
  onLogo,
  onRemoveLogo,
}: {
  form: UseFormReturn<SettingsFormValues>;
  logoPreview: string | null;
  onLogo: (file: File | undefined) => void;
  onRemoveLogo: () => void;
}) {
  const errors = form.formState.errors;
  return (
    <>
      <Card>
        <CardHeader><CardTitle>Brand &amp; business date</CardTitle></CardHeader>
        <CardContent className="grid gap-4 sm:grid-cols-3">
          <SettingsField id="brand-color" label="Brand colour" error={errors.brandColor?.message}>
            <Input id="brand-color" type="color" className="h-9 p-1" {...form.register("brandColor")} />
          </SettingsField>
          <SettingsField id="time-zone" label="Time zone" error={errors.timeZone?.message}>
            <Input id="time-zone" {...form.register("timeZone")} />
          </SettingsField>
          <SettingsField id="cutover" label="Business date cutover" error={errors.businessCutover?.message} hint="Use 03:00 for late shifts">
            <Input id="cutover" {...form.register("businessCutover")} />
          </SettingsField>
        </CardContent>
      </Card>

      <Card>
        <CardHeader><CardTitle>Logo</CardTitle></CardHeader>
        <CardContent className="space-y-3">
          <div
            className="flex items-center gap-4 rounded-md border border-dashed p-4"
            onDragOver={(event) => event.preventDefault()}
            onDrop={(event) => {
              event.preventDefault();
              onLogo(event.dataTransfer.files[0]);
            }}
          >
            {logoPreview ? (
              <img src={logoPreview} alt="Hospital logo preview" className="size-16 rounded-md object-contain" />
            ) : (
              <div className="size-16 rounded-md bg-muted" aria-hidden="true" />
            )}
            <div className="space-y-1">
              <Input
                type="file"
                accept="image/*"
                className="h-9"
                aria-label="Upload hospital logo"
                onChange={(event) => onLogo(event.target.files?.[0])}
              />
              <p className="text-xs text-muted-foreground">Drop an image here or choose a file. Keep the original beside the database.</p>
            </div>
          </div>
          <Input type="hidden" {...form.register("logoPath")} />
          <Button type="button" variant="ghost" onClick={onRemoveLogo}>
            Remove logo
          </Button>
        </CardContent>
      </Card>
    </>
  );
}

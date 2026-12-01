import { useState } from "react";
import { toast } from "sonner";

import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/shared/components/ui/card";
import { Input } from "@/shared/components/ui/input";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { useSettings, useUpdateSettings } from "../hooks/useSettings";
import { SettingsField } from "./SettingsField";

const FIELDS = [
  { key: "lab.pathologist_name", label: "Pathologist name", placeholder: "Dr. Fatima Ahmed", max: 100 },
  { key: "lab.pathologist_pmdc", label: "PMDC number", placeholder: "12345-P", max: 50 },
] as const;
type Field = (typeof FIELDS)[number];

/** Who signs printed lab reports. Each field saves when it is left or on Enter. */
export function ReportSignatoryCard() {
  const settings = useSettings();
  return (
    <Card>
      <CardHeader>
        <CardTitle>Report Signatory</CardTitle>
        <CardDescription>
          Printed under the signature line of lab reports. Both are optional; without a name the
          report says &ldquo;Pathologist&rdquo;.
        </CardDescription>
      </CardHeader>
      <CardContent className="grid gap-4 sm:grid-cols-2">
        {settings.isPending && <Skeleton className="h-16 sm:col-span-2" />}
        {settings.isError && <p className="text-sm text-destructive">{settings.error.message}</p>}
        {settings.data &&
          FIELDS.map((field) => (
            <SignatoryField key={field.key} field={field} saved={settings.data[field.key] ?? ""} />
          ))}
      </CardContent>
    </Card>
  );
}

function SignatoryField({ field, saved }: { field: Field; saved: string }) {
  const [draft, setDraft] = useState<string | null>(null);
  const update = useUpdateSettings();

  function save() {
    const value = draft?.trim();
    if (value === undefined || value === saved) {
      setDraft(null);
      return;
    }
    update.mutate([{ key: field.key, value }], {
      onSuccess: () => toast.success(`${field.label} saved`),
      onError: (error) => toast.error(error.message),
    });
  }

  return (
    <SettingsField id={field.key} label={field.label} error={update.error?.message}>
      <Input
        id={field.key}
        value={draft ?? saved}
        placeholder={field.placeholder}
        maxLength={field.max}
        onChange={(event) => setDraft(event.target.value)}
        onBlur={save}
        onKeyDown={(event) => event.key === "Enter" && event.currentTarget.blur()}
      />
    </SettingsField>
  );
}

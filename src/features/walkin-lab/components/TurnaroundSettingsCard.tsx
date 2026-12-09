import { useEffect, useState } from "react";
import { toast } from "sonner";

import { SettingsField } from "@/features/settings/components/SettingsField";
import { Button } from "@/shared/components/ui/button";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/shared/components/ui/card";
import { Input } from "@/shared/components/ui/input";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { useSaveTurnaroundSettings, useTurnaroundSettings } from "../hooks/useWalkinLab";
import { turnaroundSettingsSchema, type TurnaroundSettings } from "../schemas/walkinLabSchema";

type Key = keyof TurnaroundSettings;
const FIELDS: { key: Key; label: string; placeholder: number }[] = [
  { key: "hematologyHours", label: "Hematology (hours)", placeholder: 2 },
  { key: "biochemistryHours", label: "Biochemistry (hours)", placeholder: 4 },
  { key: "serologyHours", label: "Serology (hours)", placeholder: 24 },
  { key: "microbiologyHours", label: "Microbiology (hours)", placeholder: 48 },
  { key: "pathologyHours", label: "Pathology (hours)", placeholder: 24 },
  { key: "urineHours", label: "Urine (hours)", placeholder: 4 },
  { key: "defaultHours", label: "Other categories (hours)", placeholder: 24 },
  { key: "bufferPercent", label: "Buffer (%)", placeholder: 10 },
];

/** Reporting time on the walk-in lab receipt = slowest test + buffer. */
export function TurnaroundSettingsCard() {
  const settings = useTurnaroundSettings();
  const save = useSaveTurnaroundSettings();
  const [draft, setDraft] = useState<Record<Key, string> | null>(null);

  useEffect(() => {
    if (settings.data && !draft) {
      setDraft(Object.fromEntries(FIELDS.map((f) => [f.key, String(settings.data[f.key])])) as Record<Key, string>);
    }
  }, [settings.data, draft]);

  function submit() {
    if (!draft) return;
    const parsed = turnaroundSettingsSchema.safeParse(
      Object.fromEntries(FIELDS.map((f) => [f.key, Number(draft[f.key])])),
    );
    if (!parsed.success) {
      toast.error("Hours must be whole numbers from 1 to 720, buffer 0–100%");
      return;
    }
    save.mutate(parsed.data, {
      onSuccess: () => toast.success("Reporting times saved"),
      onError: (error) => toast.error(error.message),
    });
  }

  return (
    <Card>
      <CardHeader>
        <CardTitle>Reporting Times</CardTitle>
        <CardDescription>
          The walk-in lab receipt prints when results will be ready: the slowest test's turnaround
          plus the buffer, rounded up to the next quarter hour. A test's own turnaround (test
          catalogue) beats its category's.
        </CardDescription>
      </CardHeader>
      <CardContent className="space-y-4">
        {settings.isPending && <Skeleton className="h-32" />}
        {settings.isError && <p className="text-sm text-destructive">{settings.error.message}</p>}
        {draft && (
          <>
            <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
              {FIELDS.map((field) => (
                <SettingsField key={field.key} id={`tat-${field.key}`} label={field.label}>
                  <Input
                    id={`tat-${field.key}`}
                    type="number"
                    min={field.key === "bufferPercent" ? 0 : 1}
                    className="tabular"
                    placeholder={String(field.placeholder)}
                    value={draft[field.key]}
                    onChange={(e) => setDraft({ ...draft, [field.key]: e.target.value })}
                  />
                </SettingsField>
              ))}
            </div>
            <Button onClick={submit} loading={save.isPending}>Save reporting times</Button>
          </>
        )}
      </CardContent>
    </Card>
  );
}

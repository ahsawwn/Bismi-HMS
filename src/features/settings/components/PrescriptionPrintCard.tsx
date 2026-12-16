import { useState } from "react";
import { toast } from "sonner";

import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/shared/components/ui/card";
import { Checkbox } from "@/shared/components/ui/checkbox";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { Textarea } from "@/shared/components/ui/textarea";
import { useSettings, useUpdateSettings } from "../hooks/useSettings";
import { SettingsField } from "./SettingsField";

const OPTIONS = [
  { key: "prescription.show_vitals", label: "Print this visit's vitals (when a nurse recorded them)" },
  { key: "prescription.show_advised_tests", label: "Print \"Investigations advised\" (tests ordered on the visit)" },
] as const;

const VALID_DAYS = "prescription.valid_days";
const RED_FLAG_TEXT = "prescription.default_red_flag_text";
/** Off by default (migration 067) pending medical-director review of the seeded catalogue
 * indication/instructions text (066/056) — opposite default from OPTIONS above, so it is not
 * lumped into that array's "unset means on" checkbox logic. */
const SHOW_DRUG_PURPOSE = "prescription.show_drug_purpose";

/** What the printed prescription adds beyond the doctor's own notes. */
export function PrescriptionPrintCard() {
  const settings = useSettings();
  const update = useUpdateSettings();
  const [validDaysDraft, setValidDaysDraft] = useState<string | null>(null);
  const [redFlagDraft, setRedFlagDraft] = useState<string | null>(null);
  const data = settings.data;
  const savedValidDays = data?.[VALID_DAYS] || "30";

  function save(key: string, value: string, label = "Prescription printing") {
    update.mutate([{ key, value }], {
      onSuccess: () => toast.success(`${label} saved`),
      onError: (error) => toast.error(error.message),
    });
  }

  function saveValidDays() {
    const value = validDaysDraft?.trim();
    setValidDaysDraft(null);
    if (value === undefined || value === savedValidDays) return;
    const days = Number(value);
    if (!Number.isInteger(days) || days < 1 || days > 365) {
      toast.error("Prescription valid days must be 1–365");
      return;
    }
    save(VALID_DAYS, String(days), "Prescription validity");
  }

  function saveRedFlagText() {
    if (redFlagDraft === null) return;
    const value = redFlagDraft.trim();
    setRedFlagDraft(null);
    save(RED_FLAG_TEXT, value, "Red-flag line");
  }

  return (
    <Card>
      <CardHeader>
        <CardTitle>Prescription printing</CardTitle>
        <CardDescription>
          A section prints only when there is something to show: a visit without vitals or lab
          orders prints exactly as before. Only this visit&apos;s vitals are used.
        </CardDescription>
      </CardHeader>
      <CardContent className="space-y-3">
        {settings.isPending && <Skeleton className="h-12" />}
        {settings.isError && <p className="text-sm text-destructive">{settings.error.message}</p>}
        {data && (
          <>
            {OPTIONS.map(({ key, label }) => (
              <Label key={key} className="flex items-center gap-2 text-sm font-normal">
                <Checkbox
                  checked={data[key] !== "false"}
                  disabled={update.isPending}
                  onCheckedChange={(checked) => save(key, checked === true ? "true" : "false")}
                />
                {label}
              </Label>
            ))}
            <Label className="flex items-center gap-2 text-sm font-normal">
              <Checkbox
                checked={data[SHOW_DRUG_PURPOSE] === "true"}
                disabled={update.isPending}
                onCheckedChange={(checked) => save(SHOW_DRUG_PURPOSE, checked === true ? "true" : "false")}
              />
              Show drug purpose on prescriptions (requires medical director review of seeded drug data)
            </Label>
            <SettingsField id={VALID_DAYS} label="Prescription valid for (days)" hint="1 to 365">
              <Input
                id={VALID_DAYS}
                type="number"
                min={1}
                max={365}
                className="tabular max-w-32"
                value={validDaysDraft ?? savedValidDays}
                onChange={(event) => setValidDaysDraft(event.target.value)}
                onBlur={saveValidDays}
                onKeyDown={(event) => event.key === "Enter" && event.currentTarget.blur()}
              />
            </SettingsField>
            <SettingsField
              id={RED_FLAG_TEXT}
              label="Generic red-flag line (shown when the doctor adds no specific warning)"
              hint="Printed on the prescription footer only when the consult has no specific red-flag warning of its own."
            >
              <Textarea
                id={RED_FLAG_TEXT}
                rows={2}
                maxLength={300}
                value={redFlagDraft ?? (data[RED_FLAG_TEXT] ?? "")}
                onChange={(event) => setRedFlagDraft(event.target.value)}
                onBlur={saveRedFlagText}
              />
            </SettingsField>
          </>
        )}
      </CardContent>
    </Card>
  );
}

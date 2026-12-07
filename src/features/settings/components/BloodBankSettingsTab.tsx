import { useState } from "react";
import { toast } from "sonner";

import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/shared/components/ui/card";
import { Checkbox } from "@/shared/components/ui/checkbox";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { useSettings, useUpdateSettings } from "../hooks/useSettings";
import { SettingsField } from "./SettingsField";

const TOGGLES = [
  ["bloodbank.enabled", "Blood bank enabled", "Off keeps records readable and refuses every new receipt, request, cross-match and transfusion."],
  ["bloodbank.require_second_verification", "Require second verification", "A different lab user must verify each cross-match before the unit can be issued."],
  ["bloodbank.crossmatch_for_surgery", "Cross match required for surgery", "A surgery booked with blood units needed raises a cross-match request automatically."],
  ["bloodbank.require_reaction_review", "Require admin review of reactions", "Every transfusion reaction waits in the reaction log until an admin reviews it."],
] as const;

const NUMBERS = [
  ["bloodbank.expiry_warning_days", "Expiry warning (days)", "7", 1, 90],
  ["bloodbank.low_stock_threshold", "Low-stock threshold (units per group)", "4", 0, 100],
] as const;

/** Compatibility checks are not a setting: they are always enforced by the server. */
export function BloodBankSettingsTab() {
  const settings = useSettings();
  const update = useUpdateSettings();
  const [drafts, setDrafts] = useState<Record<string, string>>({});

  function save(key: string, value: string, label: string) {
    update.mutate([{ key, value }], {
      onSuccess: () => toast.success(`${label} saved`),
      onError: (error) => toast.error(error.message),
    });
  }

  function saveNumber(key: string, label: string, saved: string, min: number, max: number) {
    const value = drafts[key]?.trim();
    setDrafts(({ [key]: _, ...rest }) => rest);
    if (value === undefined || value === saved) return;
    const number = Number(value);
    if (!Number.isInteger(number) || number < min || number > max) {
      toast.error(`${label} must be ${min}–${max}`);
      return;
    }
    save(key, String(number), label);
  }

  return (
    <Card>
      <CardHeader>
        <CardTitle>Blood Bank</CardTitle>
        <CardDescription>
          Units come from external blood banks. ABO/Rh compatibility and expiry are always checked by the
          server on cross-match, issue and transfusion start; these options cannot switch that off.
        </CardDescription>
      </CardHeader>
      <CardContent className="grid gap-4 sm:grid-cols-2">
        {settings.isPending && <Skeleton className="h-24 sm:col-span-2" />}
        {settings.isError && <p className="text-sm text-destructive">{settings.error.message}</p>}
        {settings.data && (
          <>
            {TOGGLES.map(([key, label, hint]) => (
              <Label key={key} className="flex items-start gap-2 text-sm font-normal sm:col-span-2">
                <Checkbox checked={settings.data?.[key] !== "false"} disabled={update.isPending}
                  onCheckedChange={(checked) => save(key, checked === true ? "true" : "false", label)} />
                <span><span className="font-medium">{label}</span><span className="block text-muted-foreground">{hint}</span></span>
              </Label>
            ))}
            {NUMBERS.map(([key, label, fallback, min, max]) => {
              const saved = settings.data?.[key] || fallback;
              return (
                <SettingsField key={key} id={key} label={label} hint={`${min} to ${max}`}>
                  <Input id={key} type="number" min={min} max={max} className="tabular"
                    value={drafts[key] ?? saved}
                    onChange={(event) => setDrafts((all) => ({ ...all, [key]: event.target.value }))}
                    onBlur={() => saveNumber(key, label, saved, min, max)}
                    onKeyDown={(event) => event.key === "Enter" && event.currentTarget.blur()} />
                </SettingsField>
              );
            })}
          </>
        )}
      </CardContent>
    </Card>
  );
}

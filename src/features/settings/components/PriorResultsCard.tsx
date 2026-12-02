import { useState } from "react";
import { toast } from "sonner";

import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/shared/components/ui/card";
import { Checkbox } from "@/shared/components/ui/checkbox";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { useSettings, useUpdateSettings } from "../hooks/useSettings";
import { SettingsField } from "./SettingsField";

const SHOW = "lab.show_prior_results";
const COUNT = "lab.prior_results_count";

/** Earlier results of the same test on printed lab reports (Trend column). */
export function PriorResultsCard() {
  const settings = useSettings();
  const update = useUpdateSettings();
  const [draft, setDraft] = useState<string | null>(null);
  const shown = settings.data?.[SHOW] !== "false";
  const savedCount = settings.data?.[COUNT] || "3";

  function save(key: string, value: string, label: string) {
    update.mutate([{ key, value }], {
      onSuccess: () => toast.success(`${label} saved`),
      onError: (error) => toast.error(error.message),
    });
  }

  function saveCount() {
    const value = draft?.trim();
    setDraft(null);
    if (value === undefined || value === savedCount) return;
    const count = Number(value);
    if (!Number.isInteger(count) || count < 1 || count > 10) {
      toast.error("Number of prior results must be 1–10");
      return;
    }
    save(COUNT, String(count), "Number of prior results");
  }

  return (
    <Card>
      <CardHeader>
        <CardTitle>Prior Results</CardTitle>
        <CardDescription>
          When a patient is re-tested, the report shows earlier results of the same test from the
          last 5 years, for numeric and positive/negative tests. Lab result entry never shows them.
        </CardDescription>
      </CardHeader>
      <CardContent className="grid gap-4 sm:grid-cols-2">
        {settings.isPending && <Skeleton className="h-16 sm:col-span-2" />}
        {settings.isError && <p className="text-sm text-destructive">{settings.error.message}</p>}
        {settings.data && (
          <>
            <Label className="flex items-center gap-2 text-sm font-normal sm:col-span-2">
              <Checkbox
                checked={shown}
                disabled={update.isPending}
                onCheckedChange={(checked) =>
                  save(SHOW, checked === true ? "true" : "false", "Prior results")
                }
              />
              Show prior results on lab reports
            </Label>
            <SettingsField id={COUNT} label="Number of prior results to show" hint="1 to 10">
              <Input
                id={COUNT}
                type="number"
                min={1}
                max={10}
                className="tabular"
                disabled={!shown}
                value={draft ?? savedCount}
                onChange={(event) => setDraft(event.target.value)}
                onBlur={saveCount}
                onKeyDown={(event) => event.key === "Enter" && event.currentTarget.blur()}
              />
            </SettingsField>
          </>
        )}
      </CardContent>
    </Card>
  );
}

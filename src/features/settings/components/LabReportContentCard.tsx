import { useState } from "react";
import { toast } from "sonner";

import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/shared/components/ui/card";
import { Input } from "@/shared/components/ui/input";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { Textarea } from "@/shared/components/ui/textarea";
import { useSettings, useUpdateSettings } from "../hooks/useSettings";
import { SettingsField } from "./SettingsField";

const PERCENT = "lab.delta_check_percent";
const MIN_TESTS = "lab.delta_check_min_tests";
const ACCREDITATION = "lab.accreditation_text";
const FOOTER_EXTRA = "lab.report_footer_extra";

// Caps match each printed box's real capacity (accreditationLine ~50 chars at 8pt semibold in
// 76x4mm; footerExtra ~140 chars at 7.5pt in 76x8mm) — not the earlier, much larger 200-char cap
// that let either field overflow its box.
const TEXT_FIELDS: { key: string; label: string; hint?: string; maxLength: number }[] = [
  {
    key: ACCREDITATION,
    label: "Lab accreditation line (optional, printed in the report footer)",
    maxLength: 50,
  },
  {
    key: FOOTER_EXTRA,
    label: "Extra footer text on lab reports (optional)",
    hint: "Shown beside the verification QR on the last page of every lab report.",
    maxLength: 140,
  },
];

const parseList = (json: string | undefined) => {
  try {
    return (JSON.parse(json ?? "[]") as string[]).join("\n");
  } catch {
    return "";
  }
};

/** Delta-change flagging and footer/accreditation text printed on the premium lab report. */
export function LabReportContentCard() {
  const settings = useSettings();
  const update = useUpdateSettings();
  const [percentDraft, setPercentDraft] = useState<string | null>(null);
  const [testsDraft, setTestsDraft] = useState<string | null>(null);
  const [textDrafts, setTextDrafts] = useState<Record<string, string>>({});
  const data = settings.data;
  const savedPercent = data?.[PERCENT] || "20";

  function save(key: string, value: string, label: string) {
    update.mutate([{ key, value }], {
      onSuccess: () => toast.success(`${label} saved`),
      onError: (error) => toast.error(error.message),
    });
  }

  function savePercent() {
    const value = percentDraft?.trim();
    setPercentDraft(null);
    if (value === undefined || value === savedPercent) return;
    const percent = Number(value);
    if (!Number.isInteger(percent) || percent < 1 || percent > 100) {
      toast.error("Delta-check percent must be 1–100");
      return;
    }
    save(PERCENT, String(percent), "Delta-check percent");
  }

  function saveTests() {
    if (testsDraft === null) return;
    const list = [...new Set(testsDraft.split("\n").map((line) => line.trim().toUpperCase()).filter(Boolean))];
    setTestsDraft(null);
    save(MIN_TESTS, JSON.stringify(list), "Delta-check tests");
  }

  function saveText(key: string, label: string) {
    if (textDrafts[key] === undefined) return;
    const value = textDrafts[key].trim();
    setTextDrafts((all) => {
      const rest = { ...all };
      delete rest[key];
      return rest;
    });
    save(key, value, label);
  }

  return (
    <Card>
      <CardHeader>
        <CardTitle>Lab Report Content</CardTitle>
        <CardDescription>
          Controls when a result is flagged as significantly changed from the prior result, and the
          accreditation / footer text printed on the premium lab report.
        </CardDescription>
      </CardHeader>
      <CardContent className="grid gap-4 sm:grid-cols-2">
        {settings.isPending && <Skeleton className="h-24 sm:col-span-2" />}
        {settings.isError && <p className="text-sm text-destructive">{settings.error.message}</p>}
        {data && (
          <>
            <SettingsField
              id={PERCENT}
              label="Flag a result as significantly changed when it moves by at least (%)"
              hint="1 to 100"
            >
              <Input
                id={PERCENT}
                type="number"
                min={1}
                max={100}
                className="tabular"
                value={percentDraft ?? savedPercent}
                onChange={(event) => setPercentDraft(event.target.value)}
                onBlur={savePercent}
                onKeyDown={(event) => event.key === "Enter" && event.currentTarget.blur()}
              />
            </SettingsField>
            <SettingsField
              id={MIN_TESTS}
              label="Tests checked for a significant change against the prior result (one code per line)"
              hint="e.g. CREAT, HGB, K"
            >
              <Textarea
                id={MIN_TESTS}
                rows={4}
                value={testsDraft ?? parseList(data[MIN_TESTS])}
                onChange={(event) => setTestsDraft(event.target.value)}
                onBlur={saveTests}
              />
            </SettingsField>
            {TEXT_FIELDS.map(({ key, label, hint, maxLength }) => (
              <SettingsField key={key} id={key} label={label} hint={hint}>
                <Textarea
                  id={key}
                  rows={2}
                  maxLength={maxLength}
                  value={textDrafts[key] ?? (data[key] ?? "")}
                  onChange={(event) => setTextDrafts((all) => ({ ...all, [key]: event.target.value }))}
                  onBlur={() => saveText(key, label)}
                />
              </SettingsField>
            ))}
          </>
        )}
      </CardContent>
    </Card>
  );
}

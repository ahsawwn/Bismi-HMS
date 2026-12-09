import { useState } from "react";
import { toast } from "sonner";

import { Button } from "@/shared/components/ui/button";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/shared/components/ui/card";
import { Checkbox } from "@/shared/components/ui/checkbox";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { useCreditSamples } from "../hooks/useCreditSamples";
import { useSettings, useUpdateSettings } from "../hooks/useSettings";
import { CREDIT_DEFAULTS, formatCredit, type CreditValues } from "../lib/developerCredit";
import { SettingsField } from "./SettingsField";

const KEYS = {
  enabled: "branding.credit_enabled",
  username: "branding.credit_username",
  website: "branding.credit_website",
  format: "branding.credit_format",
} as const;

function fromSettings(data: Record<string, string>): CreditValues {
  return {
    enabled: (data[KEYS.enabled] ?? "true") !== "false",
    username: data[KEYS.username] ?? CREDIT_DEFAULTS.username,
    website: data[KEYS.website] ?? CREDIT_DEFAULTS.website,
    format: data[KEYS.format] ?? CREDIT_DEFAULTS.format,
  };
}

/** Developer credit printed small and gray at the foot of generated PDFs. */
export function BrandingSettingsTab() {
  const settings = useSettings();
  const update = useUpdateSettings();
  const samples = useCreditSamples();
  const [draft, setDraft] = useState<CreditValues | null>(null);
  const data = settings.data;
  const values = draft ?? (data ? fromSettings(data) : CREDIT_DEFAULTS);
  const credit = formatCredit(values);
  const set = (patch: Partial<CreditValues>) => setDraft({ ...values, ...patch });

  function save() {
    update.mutate(
      [
        { key: KEYS.enabled, value: values.enabled ? "true" : "false" },
        { key: KEYS.username, value: values.username.trim() },
        { key: KEYS.website, value: values.website.trim() },
        { key: KEYS.format, value: values.format.trim() || CREDIT_DEFAULTS.format },
      ],
      {
        onSuccess: () => { toast.success("Branding saved"); setDraft(null); },
        onError: (error) => toast.error(error.message),
      },
    );
  }

  function preview() {
    samples.mutate(credit, { onError: (error) => toast.error(error.message) });
  }

  return (
    <Card>
      <CardHeader>
        <CardTitle>Developer credit</CardTitle>
        <CardDescription>
          A small gray line at the bottom of printed documents. Never printed on the cross-match report,
          transfusion record, blood issue slip or surgical safety checklist.
        </CardDescription>
      </CardHeader>
      <CardContent className="grid gap-4 sm:grid-cols-2">
        {settings.isPending && <Skeleton className="h-24 sm:col-span-2" />}
        {data && (
          <>
            <Label className="flex items-center gap-2 text-sm font-normal sm:col-span-2">
              <Checkbox checked={values.enabled} onCheckedChange={(checked) => set({ enabled: checked === true })} />
              Show developer credit on printed documents
            </Label>
            <SettingsField id="credit-username" label="Username">
              <Input id="credit-username" value={values.username} maxLength={60}
                onChange={(event) => set({ username: event.target.value })} />
            </SettingsField>
            <SettingsField id="credit-website" label="Website">
              <Input id="credit-website" value={values.website} maxLength={80}
                onChange={(event) => set({ website: event.target.value })} />
            </SettingsField>
            <SettingsField id="credit-format" label="Format" hint="Use {username} and {website} as placeholders">
              <Input id="credit-format" value={values.format} maxLength={120}
                onChange={(event) => set({ format: event.target.value })} />
            </SettingsField>
            <div className="flex flex-col gap-1.5">
              <span className="text-sm font-medium">Preview</span>
              <div className="flex h-9 items-center justify-center rounded-md border bg-muted/40 px-3">
                {credit
                  ? <span className="text-[11px] tracking-wide text-muted-foreground/70">{credit}</span>
                  : <span className="text-sm text-muted-foreground">No credit will be printed</span>}
              </div>
            </div>
            <div className="flex flex-wrap justify-end gap-2 sm:col-span-2">
              <Button variant="outline" loading={samples.isPending} onClick={preview}>Preview sample</Button>
              <Button disabled={draft === null} loading={update.isPending} onClick={save}>Save</Button>
            </div>
          </>
        )}
      </CardContent>
    </Card>
  );
}

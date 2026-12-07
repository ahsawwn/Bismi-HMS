import { useState } from "react";
import { toast } from "sonner";

import { ANESTHESIA_TYPES } from "@/features/ot/schemas/otSchema";
import { Button } from "@/shared/components/ui/button";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/shared/components/ui/card";
import { Checkbox } from "@/shared/components/ui/checkbox";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { Textarea } from "@/shared/components/ui/textarea";
import { useSettings, useUpdateSettings } from "../hooks/useSettings";
import { SettingsField } from "./SettingsField";

const TOGGLES = [
  ["ot.enabled", "Surgery / OT enabled", "Off keeps records readable and refuses new bookings and theatre actions."],
  ["ot.safety_checklist_required", "Safety checklist required before start",
    "Sign-in and time-out must be completed before Start Surgery. Sign-out is always required before Complete."],
] as const;

const parseList = (json: string | undefined) => {
  try { return (JSON.parse(json ?? "[]") as string[]).join("\n"); } catch { return ""; }
};
const parseMap = (json: string | undefined) => {
  try {
    return Object.entries(JSON.parse(json ?? "{}") as Record<string, string>).map(([p, t]) => `${p} = ${t}`).join("\n");
  } catch { return ""; }
};

/** OT switches, the procedure list (one per line) and default anesthesia per procedure. */
export function OtSettingsTab() {
  const settings = useSettings();
  const update = useUpdateSettings();
  const [procedures, setProcedures] = useState<string | null>(null);
  const [defaults, setDefaults] = useState<string | null>(null);
  const [hours, setHours] = useState<Record<string, string>>({});
  const data = settings.data;

  function save(entries: { key: string; value: string }[], label: string, done?: () => void) {
    update.mutate(entries, {
      onSuccess: () => { toast.success(`${label} saved`); done?.(); },
      onError: (error) => toast.error(error.message),
    });
  }

  function saveLists() {
    const list = [...new Set((procedures ?? parseList(data?.["ot.procedure_list"])).split("\n").map((l) => l.trim()).filter(Boolean))];
    const map: Record<string, string> = {};
    for (const line of (defaults ?? parseMap(data?.["ot.default_anesthesia"])).split("\n")) {
      const [name, type] = line.split("=").map((part) => part?.trim() ?? "");
      if (!name) continue;
      if (!(ANESTHESIA_TYPES as readonly string[]).includes(type)) {
        toast.error(`Unknown anesthesia type for ${name}: use ${ANESTHESIA_TYPES.join(", ")}`);
        return;
      }
      map[name] = type;
    }
    save([{ key: "ot.procedure_list", value: JSON.stringify(list) }, { key: "ot.default_anesthesia", value: JSON.stringify(map) }],
      "Procedures", () => { setProcedures(null); setDefaults(null); });
  }

  return (
    <Card>
      <CardHeader>
        <CardTitle>Surgery / OT</CardTitle>
        <CardDescription>OT rooms are managed on the Surgery / OT page (OT rooms tab). Signed surgeries are always locked.</CardDescription>
      </CardHeader>
      <CardContent className="grid gap-4 sm:grid-cols-2">
        {settings.isPending && <Skeleton className="h-24 sm:col-span-2" />}
        {data && (
          <>
            {TOGGLES.map(([key, label, hint]) => (
              <Label key={key} className="flex items-start gap-2 text-sm font-normal sm:col-span-2">
                <Checkbox checked={data[key] !== "false"} disabled={update.isPending}
                  onCheckedChange={(checked) => save([{ key, value: checked === true ? "true" : "false" }], label)} />
                <span><span className="font-medium">{label}</span><span className="block text-muted-foreground">{hint}</span></span>
              </Label>
            ))}
            {([["ot.report_hours_before", "Report before surgery (hours)", "2"], ["ot.npo_hours", "NPO before surgery (hours)", "8"]] as const)
              .map(([key, label, fallback]) => (
                <SettingsField key={key} id={key} label={label} hint="Printed on the OT booking slip, 0 to 24">
                  <Input id={key} type="number" min={0} max={24} className="tabular" value={hours[key] ?? (data[key] || fallback)}
                    onChange={(event) => setHours((all) => ({ ...all, [key]: event.target.value }))}
                    onBlur={() => hours[key] !== undefined && save([{ key, value: hours[key].trim() }], label)} />
                </SettingsField>
              ))}
            <SettingsField id="ot-procedures" label="Procedure list (one per line)" hint="Suggested when booking; free text is still allowed">
              <Textarea id="ot-procedures" rows={10} value={procedures ?? parseList(data["ot.procedure_list"])}
                onChange={(event) => setProcedures(event.target.value)} />
            </SettingsField>
            <SettingsField id="ot-defaults" label="Default anesthesia (optional)" hint="One per line: Appendectomy = general">
              <Textarea id="ot-defaults" rows={10} value={defaults ?? parseMap(data["ot.default_anesthesia"])}
                onChange={(event) => setDefaults(event.target.value)} />
            </SettingsField>
            <div className="flex justify-end sm:col-span-2">
              <Button disabled={procedures === null && defaults === null} loading={update.isPending} onClick={saveLists}>Save procedures</Button>
            </div>
          </>
        )}
      </CardContent>
    </Card>
  );
}

import { zodResolver } from "@hookform/resolvers/zod";
import { addDays, format, parseISO } from "date-fns";
import { Controller, useForm, useWatch } from "react-hook-form";
import { toast } from "sonner";

import { Button } from "@/shared/components/ui/button";
import { Checkbox } from "@/shared/components/ui/checkbox";
import { DatePicker } from "@/shared/components/ui/date-picker";
import {
  Dialog, DialogBody, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle,
} from "@/shared/components/ui/dialog";
import { FieldError, FormErrorBanner, FormLabel } from "@/shared/components/ui/form";
import { Label } from "@/shared/components/ui/label";
import { useGuardedClose } from "@/shared/hooks/useGuardedClose";
import { createPregnancy, updatePregnancy } from "../api/gynecApi";
import { useGynecMutation } from "../hooks/useGynec";
import { gestationFromEdd } from "../lib/biometry";
import { BLOOD_GROUPS, gestationLabel } from "../lib/labels";
import { pregnancyFormSchema, type PregnancyForm, type PregnancyFormValues } from "../schemas/gynecForms";
import type { Pregnancy } from "../schemas/gynecSchema";
import { ChoiceField, NumberField, TextField } from "./fields";

function defaults(p: Pregnancy | undefined, bloodGroup: string | null): PregnancyForm {
  return {
    lmpDate: p?.lmpDate ?? "", eddByScan: p?.eddByScan ?? null,
    gravida: String(p?.gravida ?? 1), para: String(p?.para ?? 0), abortions: String(p?.abortions ?? 0),
    living: String(p?.living ?? 0), bloodGroup: p?.bloodGroup ?? bloodGroup, highRisk: p?.highRisk ?? false,
    highRiskReasons: p?.highRiskReasons.join("\n") ?? "",
  };
}

/** New pregnancy (LMP + G/P/A/L) or edit of the active one (scan EDD, high risk). */
export function PregnancyDialog({ patientId, pregnancy, bloodGroup = null, onClose }: {
  patientId: number; pregnancy?: Pregnancy; bloodGroup?: string | null; onClose: () => void;
}) {
  const form = useForm<PregnancyForm, unknown, PregnancyFormValues>({
    resolver: zodResolver(pregnancyFormSchema),
    defaultValues: defaults(pregnancy, bloodGroup),
  });
  const mutation = useGynecMutation((v: PregnancyFormValues) =>
    pregnancy ? updatePregnancy(pregnancy.id, v) : createPregnancy(patientId, v));
  const guard = useGuardedClose(form.formState.isDirty, onClose);
  const [lmp, scan, highRisk] = useWatch({ control: form.control, name: ["lmpDate", "eddByScan", "highRisk"] });
  const edd = lmp ? format(addDays(parseISO(lmp), 280), "yyyy-MM-dd") : null;
  const live = gestationFromEdd(scan || edd || "");
  const submit = form.handleSubmit((values) =>
    mutation.mutate(values, {
      onSuccess: () => { toast.success(pregnancy ? "Pregnancy updated" : "Pregnancy record started"); onClose(); },
      onError: (error) => toast.error(error.message),
    }),
  );
  const e = form.formState.errors;

  return (
    <>
      <Dialog open onOpenChange={(next) => !next && guard.requestClose()}>
        <DialogContent size="sm" {...guard.contentProps} preventClose={mutation.isPending}>
          <DialogHeader>
            <DialogTitle>{pregnancy ? "Edit pregnancy record" : "New pregnancy record"}</DialogTitle>
            <DialogDescription>EDD is LMP + 280 days; a scan EDD, when set, is used instead.</DialogDescription>
          </DialogHeader>
          <form onSubmit={submit}>
            <DialogBody className="space-y-4">
              <FormErrorBanner mutation={mutation} />
              <div className="grid gap-3 sm:grid-cols-2">
                <div className="grid gap-1.5">
                  <FormLabel htmlFor="preg-lmp" required>LMP</FormLabel>
                  <Controller control={form.control} name="lmpDate" render={({ field }) => (
                    <DatePicker id="preg-lmp" value={field.value || null} onChange={(v) => field.onChange(v ?? "")} maxDate="today" yearDropdown />
                  )} />
                  <FieldError message={e.lmpDate?.message} />
                </div>
                {pregnancy && (
                  <div className="grid gap-1.5">
                    <Label htmlFor="preg-scan-edd">EDD by scan</Label>
                    <Controller control={form.control} name="eddByScan" render={({ field }) => (
                      <DatePicker id="preg-scan-edd" value={field.value} onChange={field.onChange} clearable yearDropdown />
                    )} />
                  </div>
                )}
              </div>
              <p className="rounded-md bg-muted/50 p-2 text-sm tabular" aria-live="polite">
                EDD {scan || edd || "—"} · gestation today {gestationLabel(live)}
              </p>
              <div className="grid grid-cols-4 gap-3">
                <NumberField register={form.register} name="gravida" label="G" step="1" error={e.gravida?.message} />
                <NumberField register={form.register} name="para" label="P" step="1" error={e.para?.message} />
                <NumberField register={form.register} name="abortions" label="A" step="1" error={e.abortions?.message} />
                <NumberField register={form.register} name="living" label="L" step="1" error={e.living?.message} />
              </div>
              <ChoiceField control={form.control} name="bloodGroup" label="Blood group" options={BLOOD_GROUPS} labels={Object.fromEntries(BLOOD_GROUPS.map((g) => [g, g]))} />
              <Controller control={form.control} name="highRisk" render={({ field }) => (
                <div className="flex items-center gap-2">
                  <Checkbox id="preg-high-risk" checked={field.value} onCheckedChange={(v) => field.onChange(v === true)} />
                  <Label htmlFor="preg-high-risk">High-risk pregnancy</Label>
                </div>
              )} />
              {highRisk && (
                <TextField register={form.register} name="highRiskReasons" label="Reasons (one per line)" rows={3} />
              )}
            </DialogBody>
            <DialogFooter>
              <Button type="button" variant="outline" onClick={guard.requestClose}>Cancel</Button>
              <Button type="submit" loading={mutation.isPending}>{pregnancy ? "Save" : "Start record"}</Button>
            </DialogFooter>
          </form>
        </DialogContent>
      </Dialog>
      {guard.confirm}
    </>
  );
}

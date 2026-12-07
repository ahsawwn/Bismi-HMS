import { useState } from "react";
import { zodResolver } from "@hookform/resolvers/zod";
import { Controller, useForm, useWatch } from "react-hook-form";
import { toast } from "sonner";

import { Checkbox } from "@/shared/components/ui/checkbox";
import {
  Dialog, DialogBody, DialogContent, DialogDescription, DialogHeader, DialogTitle,
} from "@/shared/components/ui/dialog";
import { FormErrorBanner } from "@/shared/components/ui/form";
import { Label } from "@/shared/components/ui/label";
import { useGuardedClose } from "@/shared/hooks/useGuardedClose";
import { createUltrasound, signUltrasound, updateUltrasound } from "../api/gynecApi";
import { useGynecMutation } from "../hooks/useGynec";
import { useGynecAccess } from "../hooks/useGynecAccess";
import { gestationFromEdd } from "../lib/biometry";
import { isObstetric, SCAN_LABELS } from "../lib/labels";
import { ultrasoundFormSchema, type UltrasoundForm, type UltrasoundFormValues } from "../schemas/gynecForms";
import { SCAN_TYPES, type Pregnancy, type UltrasoundReport } from "../schemas/gynecSchema";
import { ChoiceField, TextField } from "./fields";
import { UltrasoundFooter } from "./UltrasoundFooter";
import { UltrasoundImages } from "./UltrasoundImages";
import { UltrasoundObstetricFields } from "./UltrasoundObstetricFields";
import { defaultsFor } from "./ultrasoundDefaults";

/**
 * Ultrasound report: save a draft any time, sign to lock it. A signed report
 * opens read-only; changing it means reopening with a reason.
 */
export function UltrasoundDialog({ patientId, visitId, pregnancy, report: initial, onClose }: {
  patientId: number; visitId: number | null; pregnancy: Pregnancy | null; report?: UltrasoundReport; onClose: () => void;
}) {
  const [report, setReport] = useState<UltrasoundReport | undefined>(initial);
  const signed = Boolean(report?.signedAt);
  const { canWrite } = useGynecAccess();
  const locked = signed || !canWrite;
  const form = useForm<UltrasoundForm, unknown, UltrasoundFormValues>({
    resolver: zodResolver(ultrasoundFormSchema),
    defaultValues: defaultsFor(report, pregnancy),
  });
  const target = { patientId, visitId: report?.visitId ?? visitId };
  const save = useGynecMutation((v: UltrasoundFormValues) => (report ? updateUltrasound(report.id, target, v) : createUltrasound(target, v)));
  const sign = useGynecMutation((id: number) => signUltrasound(id));
  const guard = useGuardedClose(form.formState.isDirty && !locked, onClose);
  const scanType = useWatch({ control: form.control, name: "scanType" });
  const obstetric = isObstetric(scanType);
  const edd = pregnancy?.eddByScan ?? pregnancy?.eddDate ?? null;
  const lmpGestation = edd ? gestationFromEdd(edd) : null;

  const persist = (then?: (saved: UltrasoundReport) => void) =>
    form.handleSubmit((values) => {
      const pregnancyId = pregnancy?.id ?? report?.pregnancyId ?? null;
      const payload = { ...values, pregnancyId: isObstetric(values.scanType) ? pregnancyId : null };
      save.mutate(payload, {
        onSuccess: (saved) => {
          setReport(saved);
          form.reset(defaultsFor(saved, pregnancy));
          if (then) then(saved);
          else toast.success("Draft saved");
        },
        onError: (error) => toast.error(error.message),
      });
    })();
  const signNow = () => persist((saved) => sign.mutate(saved.id, {
    onSuccess: (locked) => { setReport(locked); toast.success("Report signed and locked"); },
    onError: (error) => toast.error(error.message),
  }));
  const e = form.formState.errors;

  return (
    <>
      <Dialog open onOpenChange={(next) => !next && guard.requestClose()}>
        <DialogContent size="complex" {...guard.contentProps} preventClose={save.isPending || sign.isPending}>
          <DialogHeader>
            <DialogTitle>Ultrasound report{report ? ` #${report.id}` : ""}</DialogTitle>
            <DialogDescription>
              {signed ? `Signed ${report?.signedAt} by ${report?.signedByName ?? "—"}. Locked.` : "Draft — findings and impression are required to sign."}
            </DialogDescription>
          </DialogHeader>
          <DialogBody>
            <FormErrorBanner mutation={save.isError ? save : sign} />
            <fieldset className="space-y-4" disabled={locked}>
              <div className="grid gap-3 sm:grid-cols-2">
                <ChoiceField control={form.control} name="scanType" label="Scan type" options={SCAN_TYPES} labels={SCAN_LABELS} />
                <div className="grid gap-1.5">
                  <Label>Pregnancy</Label>
                  <p className="flex h-9 items-center rounded-md border bg-muted/40 px-3 text-sm">
                    {obstetric ? (pregnancy ? `${pregnancy.obstetricCode} · EDD ${edd}` : "No active pregnancy — choose a non-obstetric scan") : "Non-obstetric"}
                  </p>
                </div>
              </div>
              <TextField register={form.register} name="referralReason" label="Referral reason" />
              {obstetric ? (
                <UltrasoundObstetricFields form={form} lmpGestation={lmpGestation} />
              ) : (
                <div className="grid gap-3 sm:grid-cols-2">
                  <TextField register={form.register} name="uterusSize" label="Uterus size" />
                  <TextField register={form.register} name="ovariesFindings" label="Ovaries" rows={2} />
                  <Controller control={form.control} name="freeFluid" render={({ field }) => (
                    <div className="flex items-center gap-2">
                      <Checkbox id="us-free-fluid" checked={field.value} onCheckedChange={(v) => field.onChange(v === true)} />
                      <Label htmlFor="us-free-fluid">Free fluid seen</Label>
                    </div>
                  )} />
                </div>
              )}
              <TextField register={form.register} name="findings" label="Findings" rows={4} error={e.findings?.message} />
              <TextField register={form.register} name="impression" label="Impression" rows={2} error={e.impression?.message} />
            </fieldset>
            {report ? (
              <div className="mt-4"><UltrasoundImages report={report} editable={!locked} /></div>
            ) : (
              <p className="mt-4 text-xs text-muted-foreground">Save the draft to attach images.</p>
            )}
          </DialogBody>
          <UltrasoundFooter report={report} canWrite={canWrite} saving={save.isPending} signing={sign.isPending}
            onCancel={guard.requestClose} onSave={() => persist()} onSign={signNow} onReopened={setReport} />
        </DialogContent>
      </Dialog>
      {guard.confirm}
    </>
  );
}

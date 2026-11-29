import { Controller, type UseFormReturn } from "react-hook-form";

import { FollowUpField } from "@/features/consultations/components/FollowUpField";
import type { Consultation } from "@/features/consultations/schemas/consultationSchema";
import { formatDisplayDate } from "@/shared/components/ui/date-picker";
import { Label } from "@/shared/components/ui/label";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { Textarea } from "@/shared/components/ui/textarea";
import { emptyToNull } from "../lib/prescriptionForm";
import type { CreatePrescriptionInput } from "../schemas/prescriptionSchema";

/**
 * Complaints / diagnosis / advice / follow-up. If the visit already has a
 * consultation these are shown read-only from it instead of being re-asked.
 */
export function PrescriptionNotesFields({
  form,
  consultation,
  loading,
}: {
  form: UseFormReturn<CreatePrescriptionInput>;
  consultation: Consultation | null | undefined;
  loading: boolean;
}) {
  if (loading) return <Skeleton className="h-20 w-full" />;

  if (consultation) {
    const rows: [string, string | null][] = [
      ["Chief complaints", consultation.chiefComplaints],
      ["Diagnosis", consultation.diagnosis],
      ["Advice", consultation.advice],
      ["Follow-up", consultation.followUpOn ? formatDisplayDate(consultation.followUpOn) : null],
    ];
    return (
      <div className="space-y-1 rounded-md border bg-muted/40 p-3 text-sm">
        <p className="text-xs font-medium text-muted-foreground">From this visit's consultation</p>
        {rows
          .filter(([, value]) => value)
          .map(([label, value]) => (
            <p key={label}>
              <span className="font-medium">{label}:</span> {value}
            </p>
          ))}
      </div>
    );
  }

  return (
    <div className="space-y-4">
      <div className="grid gap-4 sm:grid-cols-2">
        <div className="flex flex-col gap-1.5">
          <Label htmlFor="presc-complaints">Complaints</Label>
          <Textarea id="presc-complaints" rows={2} {...form.register("complaints", { setValueAs: emptyToNull })} />
        </div>
        <div className="flex flex-col gap-1.5">
          <Label htmlFor="presc-diagnosis">Diagnosis</Label>
          <Textarea id="presc-diagnosis" rows={2} {...form.register("diagnosis", { setValueAs: emptyToNull })} />
        </div>
      </div>
      <div className="flex flex-col gap-1.5">
        <Label htmlFor="presc-advice">Advice</Label>
        <Textarea id="presc-advice" rows={2} {...form.register("advice", { setValueAs: emptyToNull })} />
      </div>
      <Controller
        control={form.control}
        name="followUpOn"
        render={({ field, fieldState }) => (
          <FollowUpField
            id="presc-followup"
            value={field.value}
            onChange={field.onChange}
            error={fieldState.error?.message}
          />
        )}
      />
    </div>
  );
}

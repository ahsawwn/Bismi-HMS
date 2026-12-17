import { useForm } from "react-hook-form";
import { toast } from "sonner";

import { Button } from "@/shared/components/ui/button";
import {
  Dialog,
  DialogBody,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/shared/components/ui/dialog";
import { FormErrorBanner, FormMessage } from "@/shared/components/ui/form";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { Textarea } from "@/shared/components/ui/textarea";
import { useGuardedClose } from "@/shared/hooks/useGuardedClose";
import { useRecordOpdVitals } from "../hooks/useVisitVitals";

/** Mirrors Flutter's `opdVitalFields` (temperature in °F, plus height). The
 * server stores °C; [toServerVitals] converts on submit. Reused by both the
 * nurse's and the doctor's "Record vitals" — there is no separate web widget
 * for the admission ward (that stays phone-only), but OPD vitals now has
 * this one entry point for every desktop role allowed to record them. */
const FIELDS = [
  { key: "temperatureF", label: "Temperature", unit: "°F", min: 77, max: 113, step: 0.1 },
  { key: "pulseBpm", label: "Pulse", unit: "bpm", min: 20, max: 250, step: 1 },
  { key: "bpSystolic", label: "BP systolic", unit: "mmHg", min: 40, max: 300, step: 1 },
  { key: "bpDiastolic", label: "BP diastolic", unit: "mmHg", min: 20, max: 200, step: 1 },
  { key: "spo2", label: "SpO\u2082", unit: "%", min: 50, max: 100, step: 1 },
  { key: "respiratoryRate", label: "Resp. rate", unit: "/min", min: 4, max: 80, step: 1 },
  { key: "bloodSugarMgdl", label: "Blood sugar", unit: "mg/dL", min: 10, max: 1000, step: 1 },
  { key: "weightKg", label: "Weight", unit: "kg", min: 0.3, max: 400, step: 0.1 },
  { key: "heightCm", label: "Height", unit: "cm", min: 20, max: 250, step: 0.1 },
  { key: "painScore", label: "Pain score", unit: "/10", min: 0, max: 10, step: 1 },
] as const;

type FormValues = Record<(typeof FIELDS)[number]["key"], string> & { notes: string };

const emptyValues: FormValues = {
  temperatureF: "",
  pulseBpm: "",
  bpSystolic: "",
  bpDiastolic: "",
  spo2: "",
  respiratoryRate: "",
  bloodSugarMgdl: "",
  weightKg: "",
  heightCm: "",
  painScore: "",
  notes: "",
};

/** °F → °C (two decimals), matching the Flutter conversion exactly. */
function toServerVitals(values: FormValues) {
  const num = (text: string) => (text.trim() === "" ? null : Number(text));
  const fahrenheit = num(values.temperatureF);
  return {
    temperatureC: fahrenheit == null ? null : Math.round((((fahrenheit - 32) * 5) / 9) * 100) / 100,
    pulseBpm: num(values.pulseBpm),
    bpSystolic: num(values.bpSystolic),
    bpDiastolic: num(values.bpDiastolic),
    spo2: num(values.spo2),
    respiratoryRate: num(values.respiratoryRate),
    bloodSugarMgdl: num(values.bloodSugarMgdl),
    weightKg: num(values.weightKg),
    heightCm: num(values.heightCm),
    painScore: num(values.painScore),
    notes: values.notes.trim() || null,
  };
}

/**
 * The doctor (or anyone else record_opd_vitals allows) recording a vital for
 * this visit directly, without asking the nurse. Same endpoint and server
 * validation as the nurse's phone form — this is the desktop's own entry
 * point for it, since the ward's vitals form stays phone-only.
 */
export function RecordVitalsDialog({
  visitId,
  open,
  onOpenChange,
}: {
  visitId: number;
  open: boolean;
  onOpenChange: (open: boolean) => void;
}) {
  const record = useRecordOpdVitals(visitId);
  const form = useForm<FormValues>({ defaultValues: emptyValues });
  const close = () => {
    form.reset(emptyValues);
    record.reset();
    onOpenChange(false);
  };
  const guard = useGuardedClose(form.formState.isDirty, close);

  const onSubmit = form.handleSubmit((values) => {
    const vitals = toServerVitals(values);
    const hasReading = Object.entries(vitals).some(([key, value]) => key !== "notes" && value != null);
    if (!hasReading) {
      form.setError("root", { message: "Enter at least one reading" });
      return;
    }
    record.mutate(vitals, {
      onSuccess: () => {
        toast.success("Vitals recorded");
        close();
      },
      onError: (error) => toast.error(error.message),
    });
  });

  return (
    <>
      <Dialog open={open} onOpenChange={(next) => (next ? onOpenChange(true) : guard.requestClose())}>
        <DialogContent size="sm" {...guard.contentProps}>
          <form onSubmit={onSubmit}>
            <DialogHeader>
              <DialogTitle>Record vitals</DialogTitle>
              <DialogDescription>Fill in whichever readings you have. At least one is required.</DialogDescription>
            </DialogHeader>
            <DialogBody>
              <FormErrorBanner mutation={record} />
              {form.formState.errors.root && <FormMessage>{form.formState.errors.root.message}</FormMessage>}
              <div className="grid grid-cols-2 gap-3">
                {FIELDS.map(({ key, label, unit, min, max, step }) => (
                  <div key={key} className="flex flex-col gap-1.5">
                    <Label htmlFor={`vitals-${key}`}>
                      {label} <span className="text-muted-foreground">({unit})</span>
                    </Label>
                    <Input
                      id={`vitals-${key}`}
                      type="number"
                      inputMode="decimal"
                      min={min}
                      max={max}
                      step={step}
                      className="tabular"
                      {...form.register(key)}
                    />
                  </div>
                ))}
              </div>
              <div className="flex flex-col gap-1.5">
                <Label htmlFor="vitals-notes">Notes</Label>
                <Textarea id="vitals-notes" rows={2} maxLength={500} {...form.register("notes")} />
              </div>
            </DialogBody>
            <DialogFooter>
              <Button type="button" variant="outline" className="pointer-coarse:h-11" onClick={guard.requestClose}>
                Cancel
              </Button>
              <Button type="submit" className="pointer-coarse:h-11" loading={record.isPending}>
                Save
              </Button>
            </DialogFooter>
          </form>
        </DialogContent>
      </Dialog>
      {guard.confirm}
    </>
  );
}

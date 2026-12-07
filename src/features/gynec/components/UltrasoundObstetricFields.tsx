import { useWatch, type UseFormReturn } from "react-hook-form";

import { efwPercentile, gaWeeks, weeksLabel, type Measure } from "../lib/biometry";
import { PLACENTA_GRADES, PLACENTA_POSITIONS, PRESENTATIONS } from "../lib/labels";
import type { UltrasoundForm, UltrasoundFormValues } from "../schemas/gynecForms";
import { ChoiceField, NumberField } from "./fields";

type Form = UseFormReturn<UltrasoundForm, unknown, UltrasoundFormValues>;
const n = (value: unknown) => (value === "" || value === null || value === undefined ? null : Number(value));

const BIOMETRY: { name: "bpdMm" | "hcMm" | "acMm" | "flMm"; kind: Measure; label: string }[] = [
  { name: "bpdMm", kind: "bpd", label: "BPD" },
  { name: "hcMm", kind: "hc", label: "HC" },
  { name: "acMm", kind: "ac", label: "AC" },
  { name: "flMm", kind: "fl", label: "FL" },
];

/** Fetal measurements. Hints are Hadlock estimates for reference only. */
export function UltrasoundObstetricFields({ form, lmpGestation }: {
  form: Form; lmpGestation: { weeks: number; days: number } | null;
}) {
  const { register, control } = form;
  const e = form.formState.errors;
  const values = useWatch({ control, name: ["bpdMm", "hcMm", "acMm", "flMm", "efwGrams", "gestationalAgeWeeks", "gestationalAgeDays"] });
  const [efw, weeks, days] = [n(values[4]), n(values[5]), n(values[6])];
  const centile = efwPercentile(efw, weeks, days);

  return (
    <div className="space-y-3">
      <div className="grid gap-3 sm:grid-cols-3">
        <NumberField register={register} name="gestationalAgeWeeks" label="Gestation weeks" step="1" error={e.gestationalAgeWeeks?.message}
          hint={lmpGestation ? `By dates: ${lmpGestation.weeks}w ${lmpGestation.days}d` : undefined} />
        <NumberField register={register} name="gestationalAgeDays" label="Days" step="1" error={e.gestationalAgeDays?.message} />
        <NumberField register={register} name="numberOfFetuses" label="Fetuses" step="1" error={e.numberOfFetuses?.message} />
      </div>
      <p className="text-sm font-medium">Biometry</p>
      <div className="grid gap-3 sm:grid-cols-4">
        {BIOMETRY.map((item, index) => {
          const ga = gaWeeks(item.kind, n(values[index]));
          return (
            <NumberField key={item.name} register={register} name={item.name} label={item.label} unit="mm"
              error={e[item.name]?.message} hint={ga ? `≈ ${weeksLabel(ga)}` : undefined} />
          );
        })}
      </div>
      <div className="grid gap-3 sm:grid-cols-3">
        <NumberField register={register} name="efwGrams" label="EFW" unit="g" step="1" error={e.efwGrams?.message}
          hint={centile ? `~${centile}th centile (Hadlock, display only)` : undefined} />
        <NumberField register={register} name="afiCm" label="AFI" unit="cm" error={e.afiCm?.message} />
        <NumberField register={register} name="fetalHeartRate" label="FHR" unit="bpm" step="1" error={e.fetalHeartRate?.message} />
        <ChoiceField control={control} name="placentaPosition" label="Placenta" options={PLACENTA_POSITIONS} />
        <ChoiceField control={control} name="placentaGrade" label="Placenta grade" options={PLACENTA_GRADES}
          labels={Object.fromEntries(PLACENTA_GRADES.map((g) => [g, `Grade ${g}`]))} />
        <ChoiceField control={control} name="fetalPresentation" label="Presentation" options={PRESENTATIONS} />
      </div>
    </div>
  );
}

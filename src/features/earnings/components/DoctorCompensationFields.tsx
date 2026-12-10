import { Controller, useForm } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { toast } from "sonner";

import { Button } from "@/shared/components/ui/button";
import { FormErrorBanner, FormField, FormLabel } from "@/shared/components/ui/form";
import { ControlledMoneyInput } from "@/shared/components/ui/money-input";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { formatMoney } from "@/shared/lib/utils";
import { useDoctorCompensation, useSaveDoctorCompensation } from "../hooks/useEarnings";
import {
  doctorCompensationInputSchema,
  type Compensation,
  type DoctorCompensationInput,
} from "../schemas/earningsSchema";
import { CompensationSection, ToggleRow } from "./CompensationSection";
import { PercentField } from "./PercentField";

function summaryOf(c: Compensation): string {
  const base = `Base ${formatMoney(c.baseSalaryPaise)}/month`;
  if (!c.shareEnabled) return `${base} · no shares`;
  return `${base} · consult ${c.consultationSharePercent}% · lab ${c.labSharePercent}% · home ${c.homeVisitSharePercent}%`;
}

export function DoctorCompensationFields({ doctorId }: { doctorId: number }) {
  const comp = useDoctorCompensation(doctorId);
  if (comp.isPending) return <Skeleton className="h-12 w-full" />;
  if (comp.isError) return <p className="text-sm text-destructive">{comp.error.message}</p>;
  return <DoctorCompensationForm doctorId={doctorId} comp={comp.data} />;
}

function DoctorCompensationForm({ doctorId, comp }: { doctorId: number; comp: Compensation }) {
  const save = useSaveDoctorCompensation();
  const form = useForm<DoctorCompensationInput>({
    resolver: zodResolver(doctorCompensationInputSchema),
    defaultValues: {
      baseSalaryPaise: comp.baseSalaryPaise,
      shareEnabled: comp.shareEnabled,
      consultationSharePercent: comp.consultationSharePercent,
      labSharePercent: comp.labSharePercent,
      homeVisitSharePercent: comp.homeVisitSharePercent,
      homeVisitEnabled: comp.homeVisitEnabled,
    },
  });
  const shares = form.watch("shareEnabled");
  const onSave = form.handleSubmit((input) =>
    save.mutate(
      { id: doctorId, input },
      {
        onSuccess: (saved) => {
          form.reset(form.getValues());
          toast.success(`Compensation saved for ${saved.name}`);
        },
        onError: (error) => toast.error(error.message),
      },
    ),
  );

  return (
    <CompensationSection summary={summaryOf(comp)} effectiveFrom={comp.effectiveFrom}>
      <FormErrorBanner mutation={save} />
      <FormField>
        <FormLabel htmlFor="comp-base">Base salary (monthly)</FormLabel>
        <Controller
          control={form.control}
          name="baseSalaryPaise"
          render={({ field }) => <ControlledMoneyInput id="comp-base" value={field.value} onChange={field.onChange} />}
        />
      </FormField>
      <Controller
        control={form.control}
        name="shareEnabled"
        render={({ field }) => (
          <ToggleRow id="comp-share" checked={field.value} onChange={field.onChange} label="Share enabled"
            hint="Earns a percent of what is billed on their visits, on the day of the visit." />
        )}
      />
      {shares && (
        <div className="grid gap-3 sm:grid-cols-3">
          <PercentField control={form.control} name="consultationSharePercent" label="Consultation" id="comp-consult" />
          <PercentField control={form.control} name="labSharePercent" label="Lab" id="comp-lab" />
          <PercentField control={form.control} name="homeVisitSharePercent" label="Home visit" id="comp-home" />
        </div>
      )}
      <Controller
        control={form.control}
        name="homeVisitEnabled"
        render={({ field }) => (
          <ToggleRow id="comp-home-visits" checked={field.value} onChange={field.onChange} label="Home visits enabled"
            hint="Reception can book home visits with this doctor." />
        )}
      />
      <div className="flex justify-end">
        <Button type="button" variant="secondary" loading={save.isPending} disabled={!form.formState.isDirty} onClick={onSave}>
          Save compensation
        </Button>
      </div>
    </CompensationSection>
  );
}

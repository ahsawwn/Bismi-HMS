import { Controller, useForm } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { toast } from "sonner";

import { Button } from "@/shared/components/ui/button";
import { FormErrorBanner } from "@/shared/components/ui/form";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { useSaveStaffCompensation, useStaffCompensation } from "../hooks/useEarnings";
import {
  SHARE_STAFF_ROLES,
  staffCompensationInputSchema,
  type Compensation,
  type StaffCompensationInput,
} from "../schemas/earningsSchema";
import { CompensationSection, ToggleRow } from "./CompensationSection";
import { PercentField } from "./PercentField";

/** Lab techs and nurses only; base salary stays the staff form's monthly salary. */
export function StaffCompensationFields({ staffId, role }: { staffId: number; role: string }) {
  const comp = useStaffCompensation(staffId);
  if (!(SHARE_STAFF_ROLES as readonly string[]).includes(role)) return null;
  if (comp.isPending) return <Skeleton className="h-12 w-full" />;
  if (comp.isError) return <p className="text-sm text-destructive">{comp.error.message}</p>;
  return <StaffCompensationForm staffId={staffId} comp={comp.data} />;
}

function StaffCompensationForm({ staffId, comp }: { staffId: number; comp: Compensation }) {
  const save = useSaveStaffCompensation();
  const form = useForm<StaffCompensationInput>({
    resolver: zodResolver(staffCompensationInputSchema),
    defaultValues: { shareEnabled: comp.shareEnabled, labSharePercent: comp.labSharePercent },
  });
  const shares = form.watch("shareEnabled");
  const onSave = form.handleSubmit((input) =>
    save.mutate(
      { id: staffId, input },
      {
        onSuccess: (saved) => {
          form.reset(form.getValues());
          toast.success(`Compensation saved for ${saved.name}`);
        },
        onError: (error) => toast.error(error.message),
      },
    ),
  );
  const summary = comp.shareEnabled ? `Lab share ${comp.labSharePercent}% of the day's lab revenue` : "No share — salary only";

  return (
    <CompensationSection summary={summary} effectiveFrom={comp.effectiveFrom}>
      <FormErrorBanner mutation={save} />
      <Controller
        control={form.control}
        name="shareEnabled"
        render={({ field }) => (
          <ToggleRow id="staff-share" checked={field.value} onChange={field.onChange} label="Share enabled"
            hint="Earns a percent of all lab charges billed that business day." />
        )}
      />
      {shares && (
        <div className="max-w-40">
          <PercentField control={form.control} name="labSharePercent" label="Lab" id="staff-lab-share" />
        </div>
      )}
      <div className="flex justify-end">
        <Button type="button" variant="secondary" loading={save.isPending} disabled={!form.formState.isDirty} onClick={onSave}>
          Save compensation
        </Button>
      </div>
    </CompensationSection>
  );
}

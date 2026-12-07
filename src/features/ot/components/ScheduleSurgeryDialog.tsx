import { useState } from "react";
import { zodResolver } from "@hookform/resolvers/zod";
import { Controller, useForm, type Control, type FieldErrors, type UseFormRegister } from "react-hook-form";
import { useNavigate } from "react-router-dom";

import { useAuth } from "@/features/auth/providers/AuthProvider";
import { componentLabel } from "@/features/bloodbank/lib/bloodbank";
import { COMPONENTS } from "@/features/bloodbank/schemas/bloodbankSchema";
import { Button } from "@/shared/components/ui/button";
import {
  Dialog, DialogBody, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle,
} from "@/shared/components/ui/dialog";
import { FormErrorBanner } from "@/shared/components/ui/form";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { ControlledMoneyInput } from "@/shared/components/ui/money-input";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/shared/components/ui/select";
import { useGuardedClose } from "@/shared/hooks/useGuardedClose";
import { scheduleSurgery, updateSurgery } from "../api/otApi";
import { useOtAccess } from "../hooks/useOtAccess";
import { useSurgeryMutation } from "../hooks/useOtMutations";
import { planFormSchema, scheduleFormSchema, type PlanForm, type ScheduleForm } from "../schemas/otForms";
import type { Surgery } from "../schemas/otSchema";
import { PlanFields } from "./schedule/PlanFields";
import { VisitChooser } from "./schedule/VisitChooser";

const tomorrow = () => new Date(Date.now() + 86_400_000).toISOString().slice(0, 10);

function defaults(surgery: Surgery | undefined, doctorId: number | null, procedure = ""): ScheduleForm {
  return {
    otRoomId: surgery?.otRoomId ?? 0,
    scheduledDate: surgery?.scheduledDate ?? tomorrow(),
    scheduledStart: surgery?.scheduledStart ?? "09:00",
    scheduledDurationMinutes: surgery?.scheduledDurationMinutes ?? 60,
    primarySurgeonId: surgery?.primarySurgeonId ?? doctorId ?? 0,
    assistantSurgeonId: surgery?.assistantSurgeonId ?? null,
    anesthetistId: surgery?.anesthetistId ?? null,
    scrubNurseId: surgery?.scrubNurseId ?? null,
    circulatingNurseId: surgery?.circulatingNurseId ?? null,
    procedureName: surgery?.procedureName ?? procedure,
    diagnosis: surgery?.diagnosis ?? "",
    anesthesiaType: (surgery?.anesthesiaType as ScheduleForm["anesthesiaType"]) ?? null,
    preOpNotes: surgery?.preOpNotes ?? "",
    fitnessStatus: (surgery?.fitnessStatus as ScheduleForm["fitnessStatus"]) ?? null,
    consentConfirmed: surgery?.consentConfirmed ?? false,
    notes: surgery?.notes ?? "",
    otChargePaise: 0, surgeryChargePaise: 0, anesthesiaChargePaise: 0, bloodUnits: 0, bloodComponent: "prbc",
  };
}

/** Book a surgery (from the OT page or a visit) or edit one before it starts. */
export function ScheduleSurgeryDialog({ visitId: fixedVisit, surgery, onClose, initialProcedure, stayOnPage }: {
  visitId?: number; surgery?: Surgery; onClose: () => void;
  /** Pre-filled procedure, e.g. a C-section referred from an obstetric consult. */
  initialProcedure?: string;
  /** Keep the caller's screen (an open consult) instead of opening the surgery. */
  stayOnPage?: boolean;
}) {
  const navigate = useNavigate();
  const { user } = useAuth();
  const access = useOtAccess();
  const [visitId, setVisitId] = useState<number | null>(fixedVisit ?? surgery?.visitId ?? null);
  const form = useForm<ScheduleForm>({
    resolver: zodResolver(surgery ? (planFormSchema as never) : scheduleFormSchema),
    defaultValues: defaults(surgery, user?.doctorId ?? null, initialProcedure),
  });
  const mutation = useSurgeryMutation(
    (values: ScheduleForm) => (surgery ? updateSurgery(surgery.id, values as PlanForm) : scheduleSurgery(visitId ?? 0, values)),
    surgery ? "Surgery updated" : "Surgery scheduled",
  );
  const guard = useGuardedClose(form.formState.isDirty, onClose);
  const submit = form.handleSubmit((values) =>
    mutation.mutate(values, {
      onSuccess: (detail) => { onClose(); if (!surgery && !stayOnPage) void navigate(`/ot/surgery/${detail.surgery.id}`); },
    }),
  );
  const planControl = form.control as unknown as Control<PlanForm>;

  return (
    <>
      <Dialog open onOpenChange={(next) => !next && guard.requestClose()}>
        <DialogContent size="complex" preventClose={mutation.isPending} {...guard.contentProps}>
          <DialogHeader>
            <DialogTitle>{surgery ? "Edit surgery" : "Schedule surgery"}</DialogTitle>
            <DialogDescription>The room is checked for overlapping bookings; inactive doctors are refused.</DialogDescription>
          </DialogHeader>
          <form onSubmit={submit}>
            <DialogBody>
              <FormErrorBanner mutation={mutation} />
              {!surgery && fixedVisit === undefined && <VisitChooser visitId={visitId} onChange={setVisitId} />}
              <PlanFields control={planControl} register={form.register as unknown as UseFormRegister<PlanForm>}
                errors={form.formState.errors as FieldErrors<PlanForm>} />
              {!surgery && (
                <div className="grid gap-3 sm:grid-cols-3">
                  {access.canPrice && ([
                    ["surgeryChargePaise", "Surgery charge"], ["otChargePaise", "OT charge"], ["anesthesiaChargePaise", "Anesthesia charge"],
                  ] as const).map(([name, label]) => (
                    <div key={name} className="grid gap-1.5">
                      <Label htmlFor={name}>{label}</Label>
                      <Controller control={form.control} name={name} render={({ field }) => (
                        <ControlledMoneyInput id={name} value={field.value} onChange={field.onChange} />
                      )} />
                    </div>
                  ))}
                  <div className="grid gap-1.5">
                    <Label htmlFor="blood-units">Blood to cross-match (units)</Label>
                    <Input id="blood-units" type="number" min={0} max={10} className="tabular"
                      {...form.register("bloodUnits", { valueAsNumber: true })} />
                  </div>
                  <div className="grid gap-1.5">
                    <Label htmlFor="blood-component">Component</Label>
                    <Controller control={form.control} name="bloodComponent" render={({ field }) => (
                      <Select value={field.value} onValueChange={field.onChange}>
                        <SelectTrigger id="blood-component" className="w-full"><SelectValue /></SelectTrigger>
                        <SelectContent>{COMPONENTS.map((c) => <SelectItem key={c} value={c}>{componentLabel(c)}</SelectItem>)}</SelectContent>
                      </Select>
                    )} />
                  </div>
                </div>
              )}
            </DialogBody>
            <DialogFooter>
              <Button type="button" variant="outline" onClick={guard.requestClose}>Cancel</Button>
              <Button type="submit" loading={mutation.isPending} disabled={!surgery && !visitId}>
                {surgery ? "Save changes" : "Schedule"}
              </Button>
            </DialogFooter>
          </form>
        </DialogContent>
      </Dialog>
      {guard.confirm}
    </>
  );
}

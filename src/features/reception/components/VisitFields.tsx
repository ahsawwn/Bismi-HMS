import { Controller, type UseFormReturn } from "react-hook-form";

import { useAvailableDoctors } from "@/features/doctors/hooks/useDoctors";
import type { AvailableDoctor } from "@/features/doctors/schemas/doctorSchema";
import { useOnDutyNurses } from "@/features/nursing/hooks/useNursing";
import { Badge } from "@/shared/components/ui/badge";
import { Field } from "@/features/patients/components/registration/Field";
import { ToggleRow } from "@/features/earnings/components/CompensationSection";
import { Input } from "@/shared/components/ui/input";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/shared/components/ui/select";
import type { VisitFormValues } from "../schemas/receptionSchema";

const emptyToNull = {
  setValueAs: (value: unknown) =>
    value === "" || value === null || value === undefined ? null : String(value),
};

function statusBadge(doctor: AvailableDoctor) {
  const note = doctor.statusNote ?? (doctor.onDuty ? "On duty" : "Off duty");
  const variant = doctor.availableNow ? "secondary" : doctor.statusNote === "Not checked in" ? "outline" : "destructive";
  return <Badge variant={variant} className="ml-2 font-normal">{note}</Badge>;
}

/** On duty first, then checked in but off duty, then never checked in today. */
function rank(doctor: AvailableDoctor): number {
  if (doctor.availableNow) return 0;
  if (doctor.statusNote === "Not checked in") return 2;
  return 1;
}

/** Doctor (off-duty doctors are listed but cannot take a visit) and reception notes. */
export function VisitFields({ form }: { form: UseFormReturn<VisitFormValues> }) {
  const doctors = useAvailableDoctors();
  // On duty first, then checked-in-but-off-duty, then never checked in today.
  const everyone = [...(doctors.data ?? [])].sort((a, b) => rank(a) - rank(b));
  const available = everyone.filter((doctor) => doctor.onDuty);
  const doctorId = form.watch("doctorId");
  const takesHomeVisits = available.some((doctor) => doctor.id === doctorId && doctor.homeVisitEnabled);
  const homeVisit = form.watch("homeVisit");
  const nurses = useOnDutyNurses();
  return (
    <div className="grid gap-4 sm:grid-cols-2">
      <Field
        label="Doctor"
        htmlFor="reception-doctor"
        required
        error={form.formState.errors.doctorId && "Choose a doctor"}
      >
        <Controller
          control={form.control}
          name="doctorId"
          render={({ field }) => (
            <Select
              value={field.value ? String(field.value) : ""}
              onValueChange={(value) => {
                field.onChange(Number(value));
                form.setValue("homeVisit", false);
              }}
            >
              <SelectTrigger id="reception-doctor" className="w-full">
                <SelectValue placeholder="Select an on-duty doctor" />
              </SelectTrigger>
              <SelectContent>
                {everyone.map((doctor) => (
                  <SelectItem key={doctor.id} value={String(doctor.id)} disabled={!doctor.onDuty}>
                    {doctor.name}
                    {doctor.specialty ? ` · ${doctor.specialty}` : ""}
                    {statusBadge(doctor)}
                  </SelectItem>
                ))}
              </SelectContent>
            </Select>
          )}
        />
        {!doctors.isPending && available.length === 0 && (
          <p className="text-xs text-muted-foreground">
            No doctor is on duty. Ask a doctor to switch on duty before registering patients.
          </p>
        )}
      </Field>
      <Field label="Reception notes (optional)" htmlFor="reception-notes">
        <Input
          id="reception-notes"
          maxLength={500}
          placeholder="e.g. Walk-in, referred by clinic"
          {...form.register("notes", emptyToNull)}
        />
      </Field>
      {takesHomeVisits && (
        <div className="sm:col-span-2">
          <Controller
            control={form.control}
            name="homeVisit"
            render={({ field }) => (
              <ToggleRow id="reception-home-visit" checked={field.value} onChange={(checked) => {
                field.onChange(checked);
                if (!checked) form.setValue("homeVisitNurseStaffId", null);
              }} label="Home visit"
                hint="The doctor visits the patient at home; the fee counts as home-visit earnings." />
            )}
          />
          <p className="mt-1 text-xs text-muted-foreground">
            Scheduling for later, or sending a nurse without this doctor? Use "Schedule home visit" on the
            Queue page instead — it does not need a doctor on duty right now.
          </p>
        </div>
      )}
      {takesHomeVisits && homeVisit && (
        <Field label="Nurse (optional)" htmlFor="reception-home-visit-nurse">
          <Controller
            control={form.control}
            name="homeVisitNurseStaffId"
            render={({ field }) => (
              <Select
                value={field.value ? String(field.value) : "none"}
                onValueChange={(value) => field.onChange(value === "none" ? null : Number(value))}
              >
                <SelectTrigger id="reception-home-visit-nurse" className="w-full">
                  <SelectValue placeholder="No nurse" />
                </SelectTrigger>
                <SelectContent>
                  <SelectItem value="none">No nurse — doctor goes alone</SelectItem>
                  {(nurses.data ?? []).map((nurse) => (
                    <SelectItem key={nurse.userId} value={String(nurse.staffId)}>
                      {nurse.name}
                    </SelectItem>
                  ))}
                </SelectContent>
              </Select>
            )}
          />
          {!nurses.isPending && (nurses.data ?? []).length === 0 && (
            <p className="text-xs text-muted-foreground">
              No nurses on duty right now — the home visit will go ahead without one.
            </p>
          )}
        </Field>
      )}
    </div>
  );
}

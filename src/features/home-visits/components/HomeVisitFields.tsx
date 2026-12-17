import { Controller, type UseFormReturn } from "react-hook-form";

import { useDoctors } from "@/features/doctors/hooks/useDoctors";
import { useOnDutyNurses } from "@/features/nursing/hooks/useNursing";
import { Field } from "@/features/patients/components/registration/Field";
import { DatePicker } from "@/shared/components/ui/date-picker";
import { Input } from "@/shared/components/ui/input";
import { ControlledMoneyInput } from "@/shared/components/ui/money-input";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/shared/components/ui/select";
import { Textarea } from "@/shared/components/ui/textarea";
import type { HomeVisitFormValues } from "../schemas/homeVisitSchema";

/** Doctor and nurse are each optional; the dialog refuses neither picked. */
export function HomeVisitFields({ form }: { form: UseFormReturn<HomeVisitFormValues> }) {
  const doctors = useDoctors();
  const nurses = useOnDutyNurses();
  const eligibleDoctors = (doctors.data ?? []).filter((doctor) => doctor.active && doctor.homeVisitEnabled);
  const neitherError = form.formState.errors.nurseStaffId?.message;

  return (
    <div className="grid gap-4 sm:grid-cols-2">
      <Field label="Doctor (optional)" htmlFor="home-visit-doctor">
        <Controller
          control={form.control}
          name="doctorId"
          render={({ field }) => (
            <Select
              value={field.value ? String(field.value) : "none"}
              onValueChange={(value) => field.onChange(value === "none" ? null : Number(value))}
            >
              <SelectTrigger id="home-visit-doctor" className="w-full">
                <SelectValue placeholder="No doctor" />
              </SelectTrigger>
              <SelectContent>
                <SelectItem value="none">No doctor</SelectItem>
                {eligibleDoctors.map((doctor) => (
                  <SelectItem key={doctor.id} value={String(doctor.id)}>
                    {doctor.name}
                    {doctor.specialty ? ` · ${doctor.specialty}` : ""}
                  </SelectItem>
                ))}
              </SelectContent>
            </Select>
          )}
        />
        {!doctors.isPending && eligibleDoctors.length === 0 && (
          <p className="text-xs text-muted-foreground">
            No doctor takes home visits yet (Settings → Doctors).
          </p>
        )}
      </Field>
      <Field label="Nurse (optional)" htmlFor="home-visit-nurse" error={neitherError}>
        <Controller
          control={form.control}
          name="nurseStaffId"
          render={({ field }) => (
            <Select
              value={field.value ? String(field.value) : "none"}
              onValueChange={(value) => field.onChange(value === "none" ? null : Number(value))}
            >
              <SelectTrigger id="home-visit-nurse" className="w-full" aria-invalid={Boolean(neitherError)}>
                <SelectValue placeholder="No nurse" />
              </SelectTrigger>
              <SelectContent>
                <SelectItem value="none">No nurse</SelectItem>
                {(nurses.data ?? []).map((nurse) => (
                  <SelectItem key={nurse.userId} value={String(nurse.staffId)}>
                    {nurse.name}
                  </SelectItem>
                ))}
              </SelectContent>
            </Select>
          )}
        />
      </Field>
      <Field
        label="Address"
        htmlFor="home-visit-address"
        required
        className="sm:col-span-2"
        error={form.formState.errors.address?.message}
      >
        <Textarea
          id="home-visit-address"
          rows={2}
          placeholder="House / street / area"
          {...form.register("address")}
        />
      </Field>
      <Field
        label="Date"
        htmlFor="home-visit-date"
        required
        error={form.formState.errors.scheduledDate?.message}
      >
        <Controller
          control={form.control}
          name="scheduledDate"
          render={({ field }) => (
            <DatePicker id="home-visit-date" value={field.value} onChange={(v) => field.onChange(v ?? "")} minDate="today" />
          )}
        />
      </Field>
      <Field
        label="Time"
        htmlFor="home-visit-time"
        required
        error={form.formState.errors.scheduledTime?.message}
      >
        <Input id="home-visit-time" type="time" {...form.register("scheduledTime")} />
      </Field>
      <Field
        label="Charge (Rs)"
        htmlFor="home-visit-charge"
        required
        error={form.formState.errors.chargePaise?.message}
      >
        <Controller
          control={form.control}
          name="chargePaise"
          render={({ field }) => (
            <ControlledMoneyInput id="home-visit-charge" value={field.value} onChange={field.onChange} />
          )}
        />
      </Field>
      <Field label="Notes (optional)" htmlFor="home-visit-notes" className="sm:col-span-2">
        <Input id="home-visit-notes" maxLength={500} {...form.register("notes", {
          setValueAs: (v: unknown) => (v === "" || v === null || v === undefined ? null : String(v)),
        })} />
      </Field>
    </div>
  );
}

import { Controller, type Control, type FieldErrors, type UseFormRegister, useWatch } from "react-hook-form";

import { useDoctors } from "@/features/doctors/hooks/useDoctors";
import { Checkbox } from "@/shared/components/ui/checkbox";
import { DatePicker } from "@/shared/components/ui/date-picker";
import { FieldError, FormLabel } from "@/shared/components/ui/form";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { Textarea } from "@/shared/components/ui/textarea";
import { useOtNurses, useOtRooms, useOtSettings } from "../../hooks/useOt";
import { drName, titleCase } from "../../lib/ot";
import type { PlanForm } from "../../schemas/otForms";
import { ANESTHESIA_TYPES, FITNESS } from "../../schemas/otSchema";
import { IdSelect, TextSelect } from "./IdSelect";

interface Props {
  // Works for PlanForm and ScheduleForm (which extends it).
  control: Control<PlanForm>;
  register: UseFormRegister<PlanForm>;
  errors: FieldErrors<PlanForm>;
}

/** Room, time, team, procedure and pre-op fields shared by booking and editing. */
export function PlanFields({ control, register, errors }: Props) {
  const rooms = useOtRooms().data ?? [];
  const doctors = (useDoctors().data ?? []).filter((doctor) => doctor.active);
  const nurses = useOtNurses().data ?? [];
  const settings = useOtSettings().data;
  const [anesthetistId, anesthesiaType] = useWatch({ control, name: ["anesthetistId", "anesthesiaType"] });
  const doctorOptions = doctors.map((doctor) => ({ id: doctor.id, label: drName(doctor.name) }));
  const nurseOptions = nurses.map((nurse) => ({ id: nurse.id, label: nurse.name }));
  const idField = (name: keyof PlanForm, label: string, options: { id: number; label: string }[], optional: boolean) => (
    <div className="grid gap-1.5">
      <FormLabel htmlFor={`plan-${name}`} required={!optional}>{label}</FormLabel>
      <Controller control={control} name={name} render={({ field }) => (
        <IdSelect id={`plan-${name}`} value={field.value as number | null} onChange={field.onChange}
          options={options} optional={optional} />
      )} />
      <FieldError message={errors[name]?.message} />
    </div>
  );

  return (
    <>
      <div className="grid gap-3 sm:grid-cols-2">
        <div className="grid gap-1.5 sm:col-span-2">
          <FormLabel htmlFor="plan-procedure" required>Procedure</FormLabel>
          <Input id="plan-procedure" list="ot-procedures" {...register("procedureName")} />
          <datalist id="ot-procedures">{settings?.procedureList.map((name) => <option key={name} value={name} />)}</datalist>
          <FieldError message={errors.procedureName?.message} />
        </div>
        {idField("otRoomId", "OT room", rooms.map((room) => ({ id: room.id, label: `${room.name} (${room.roomType})` })), false)}
        <div className="grid gap-1.5">
          <FormLabel htmlFor="plan-date" required>Date</FormLabel>
          <Controller control={control} name="scheduledDate" render={({ field }) => (
            <DatePicker id="plan-date" value={field.value || null} onChange={(v) => field.onChange(v ?? "")} />
          )} />
          <FieldError message={errors.scheduledDate?.message} />
        </div>
        <div className="grid gap-1.5">
          <FormLabel htmlFor="plan-start" required>Start (24h)</FormLabel>
          <Input id="plan-start" type="time" className="tabular" {...register("scheduledStart")} />
          <FieldError message={errors.scheduledStart?.message} />
        </div>
        <div className="grid gap-1.5">
          <FormLabel htmlFor="plan-duration" required>Duration (minutes)</FormLabel>
          <Input id="plan-duration" type="number" min={5} max={1440} className="tabular"
            {...register("scheduledDurationMinutes", { valueAsNumber: true })} />
          <FieldError message={errors.scheduledDurationMinutes?.message} />
        </div>
        {idField("primarySurgeonId", "Surgeon", doctorOptions, false)}
        {idField("assistantSurgeonId", "Assistant surgeon", doctorOptions, true)}
        {idField("anesthetistId", "Anesthetist", doctorOptions, true)}
        <div className="grid gap-1.5">
          <Label htmlFor="plan-anesthesia">Anesthesia type</Label>
          <Controller control={control} name="anesthesiaType" render={({ field }) => (
            <TextSelect id="plan-anesthesia" value={field.value} onChange={field.onChange} options={ANESTHESIA_TYPES} label={titleCase} />
          )} />
          {anesthesiaType && anesthesiaType !== "local" && anesthetistId == null && (
            <p className="text-sm text-muted-foreground">Warning: no anesthetist assigned.</p>
          )}
        </div>
        {idField("scrubNurseId", "Scrub nurse", nurseOptions, true)}
        {idField("circulatingNurseId", "Circulating nurse", nurseOptions, true)}
      </div>
      <div className="grid gap-3 sm:grid-cols-2">
        <div className="grid gap-1.5 sm:col-span-2">
          <Label htmlFor="plan-diagnosis">Diagnosis</Label>
          <Input id="plan-diagnosis" {...register("diagnosis")} />
        </div>
        <div className="grid gap-1.5">
          <Label htmlFor="plan-fitness">Fitness for surgery</Label>
          <Controller control={control} name="fitnessStatus" render={({ field }) => (
            <TextSelect id="plan-fitness" value={field.value} onChange={field.onChange} options={FITNESS} label={titleCase} />
          )} />
        </div>
        <Label className="flex items-center gap-2 self-end pb-2 font-normal">
          <Controller control={control} name="consentConfirmed" render={({ field }) => (
            <Checkbox checked={field.value} onCheckedChange={(checked) => field.onChange(checked === true)} />
          )} />
          Signed consent confirmed
        </Label>
        <div className="grid gap-1.5 sm:col-span-2">
          <Label htmlFor="plan-preop">Pre-op clinical notes</Label>
          <Textarea id="plan-preop" rows={2} {...register("preOpNotes")} />
        </div>
      </div>
    </>
  );
}

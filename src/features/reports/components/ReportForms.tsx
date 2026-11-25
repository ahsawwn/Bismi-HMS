import { Controller, useForm } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { format, startOfMonth } from "date-fns";
import { FileDown } from "lucide-react";
import { z } from "zod";
import type { UseMutationResult } from "@tanstack/react-query";

import { useShifts } from "@/features/shifts/hooks/useShifts";
import { Button } from "@/shared/components/ui/button";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/shared/components/ui/select";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { isoDateSchema } from "@/shared/schemas/primitives";
import {
  dateRangeSchema,
  monthSchema,
  type DateRangeInput,
} from "../schemas/reportSchema";

const today = format(new Date(), "yyyy-MM-dd");
const monthStart = format(startOfMonth(new Date()), "yyyy-MM-dd");
const currentMonth = today.slice(0, 7);

const dateFormSchema = z.object({ date: isoDateSchema });
const monthFormSchema = z.object({ month: monthSchema });

function SubmitButton({ mutation, label }: { mutation: { isPending: boolean }; label: string }) {
  return (
    <Button type="submit" disabled={mutation.isPending}>
      <FileDown />
      {mutation.isPending ? "Generating…" : label}
    </Button>
  );
}

function FieldError({ message }: { message?: string }) {
  return message ? <p role="alert" className="text-xs text-destructive">{message}</p> : null;
}

export function ShiftReportForm({
  mutation,
}: {
  mutation: UseMutationResult<string, Error, number, unknown>;
}) {
  const shifts = useShifts();
  const form = useForm<{ shiftId: number }>({
    defaultValues: { shiftId: 0 },
  });

  if (shifts.isPending) return <Skeleton className="h-24 w-full" />;
  if (shifts.isError) {
    return <p className="text-sm text-destructive">{shifts.error.message}</p>;
  }

  const onSubmit = form.handleSubmit((values) => {
    if (values.shiftId <= 0) {
      form.setError("shiftId", { message: "Choose a shift" });
      return;
    }
    mutation.mutate(values.shiftId);
  });

  return (
    <form onSubmit={onSubmit} className="space-y-4">
      <div className="space-y-2">
        <Label htmlFor="report-shift">Shift</Label>
        <Controller
          control={form.control}
          name="shiftId"
          render={({ field }) => (
            <Select
              value={field.value === 0 ? "" : String(field.value)}
              onValueChange={(value) => field.onChange(Number(value))}
            >
              <SelectTrigger id="report-shift">
                <SelectValue placeholder="Select a shift" />
              </SelectTrigger>
              <SelectContent>
                {shifts.data.map((shift) => (
                  <SelectItem key={shift.id} value={String(shift.id)}>
                    #{shift.id} · {shift.shiftType} · {shift.businessDate}
                  </SelectItem>
                ))}
              </SelectContent>
            </Select>
          )}
        />
        <FieldError message={form.formState.errors.shiftId?.message} />
      </div>
      <SubmitButton mutation={mutation} label="Generate shift report" />
    </form>
  );
}

export function DailyReportForm({
  mutation,
}: {
  mutation: UseMutationResult<string, Error, string, unknown>;
}) {
  const form = useForm<z.infer<typeof dateFormSchema>>({
    resolver: zodResolver(dateFormSchema),
    defaultValues: { date: today },
  });

  return (
    <form onSubmit={form.handleSubmit((values) => mutation.mutate(values.date))} className="space-y-4">
      <div className="space-y-2">
        <Label htmlFor="report-date">Business date</Label>
        <Input id="report-date" type="date" {...form.register("date")} />
        <FieldError message={form.formState.errors.date?.message} />
      </div>
      <SubmitButton mutation={mutation} label="Generate daily report" />
    </form>
  );
}

export function MonthlyReportForm({
  mutation,
}: {
  mutation: UseMutationResult<string, Error, string, unknown>;
}) {
  const form = useForm<z.infer<typeof monthFormSchema>>({
    resolver: zodResolver(monthFormSchema),
    defaultValues: { month: currentMonth },
  });

  return (
    <form onSubmit={form.handleSubmit((values) => mutation.mutate(values.month))} className="space-y-4">
      <div className="space-y-2">
        <Label htmlFor="report-month">Month</Label>
        <Input id="report-month" type="month" {...form.register("month")} />
        <FieldError message={form.formState.errors.month?.message} />
      </div>
      <SubmitButton mutation={mutation} label="Generate monthly report" />
    </form>
  );
}

export function RangeReportForm({
  mutation,
  label,
}: {
  mutation: UseMutationResult<string, Error, DateRangeInput, unknown>;
  label: string;
}) {
  const form = useForm<DateRangeInput>({
    resolver: zodResolver(dateRangeSchema),
    defaultValues: { startDate: monthStart, endDate: today },
  });

  return (
    <form onSubmit={form.handleSubmit((values) => mutation.mutate(values))} className="space-y-4">
      <div className="grid gap-4 sm:grid-cols-2">
        <div className="space-y-2">
          <Label htmlFor={`${label}-start`}>From</Label>
          <Input id={`${label}-start`} type="date" {...form.register("startDate")} />
          <FieldError message={form.formState.errors.startDate?.message} />
        </div>
        <div className="space-y-2">
          <Label htmlFor={`${label}-end`}>To</Label>
          <Input id={`${label}-end`} type="date" {...form.register("endDate")} />
          <FieldError message={form.formState.errors.endDate?.message} />
        </div>
      </div>
      <SubmitButton mutation={mutation} label={label} />
    </form>
  );
}

import { Controller, useForm } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { format, startOfMonth } from "date-fns";
import { FileDown } from "lucide-react";
import { z } from "zod";
import type { UseMutationResult } from "@tanstack/react-query";

import { useInvoices } from "@/features/invoices/hooks/useInvoices";
import { useShifts } from "@/features/shifts/hooks/useShifts";
import { useStaff } from "@/features/staff/hooks/useStaff";
import { Button } from "@/shared/components/ui/button";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/shared/components/ui/select";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { formatMoney } from "@/shared/lib/utils";
import { idSchema, isoDateSchema } from "@/shared/schemas/primitives";
import { ControlledDatePicker } from "@/shared/components/ui/controlled-date-picker";
import {
  dateRangeSchema,
  monthSchema,
  payslipSchema,
  type DateRangeInput,
  type PayslipInput,
} from "../schemas/reportSchema";

const today = format(new Date(), "yyyy-MM-dd");
const monthStart = format(startOfMonth(new Date()), "yyyy-MM-dd");
const currentMonth = today.slice(0, 7);

const dateFormSchema = z.object({ date: isoDateSchema });
const monthFormSchema = z.object({ month: monthSchema });
const selectionSchema = z.object({ id: idSchema });

function SubmitButton({ mutation, label }: { mutation: { isPending: boolean }; label: string }) {
  return (
    <Button type="submit" loading={mutation.isPending}>
      <FileDown />
      {mutation.isPending ? "Generating…" : label}
    </Button>
  );
}

function FieldError({ message }: { message?: string }) {
  return message ? <p role="alert" className="mt-1.5 text-sm text-destructive">{message}</p> : null;
}

export function ShiftReportForm({
  mutation,
}: {
  mutation: UseMutationResult<string, Error, number, unknown>;
}) {
  const shifts = useShifts();
  const form = useForm<z.infer<typeof selectionSchema>>({
    resolver: zodResolver(selectionSchema),
    defaultValues: { id: 0 },
  });

  if (shifts.isPending) return <Skeleton className="h-24 w-full" />;
  if (shifts.isError) {
    return <p className="text-sm text-destructive">{shifts.error.message}</p>;
  }

  const onSubmit = form.handleSubmit((values) => mutation.mutate(values.id));

  return (
    <form onSubmit={onSubmit} className="space-y-4">
      <div className="space-y-2">
        <Label htmlFor="report-shift">Shift</Label>
        <Controller
          control={form.control}
          name="id"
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
        <FieldError message={form.formState.errors.id?.message} />
      </div>
      <SubmitButton mutation={mutation} label="Generate shift report" />
    </form>
  );
}

export function InvoiceReportForm({
  mutation,
}: {
  mutation: UseMutationResult<string, Error, number, unknown>;
}) {
  const invoices = useInvoices();
  const form = useForm<z.infer<typeof selectionSchema>>({
    resolver: zodResolver(selectionSchema),
    defaultValues: { id: 0 },
  });

  if (invoices.isPending) return <Skeleton className="h-24 w-full" />;
  if (invoices.isError) {
    return <p className="text-sm text-destructive">{invoices.error.message}</p>;
  }
  if (invoices.data.length === 0) {
    return <p className="text-sm text-muted-foreground">No completed invoices yet.</p>;
  }

  return (
    <form
      onSubmit={form.handleSubmit((values) => mutation.mutate(values.id))}
      className="space-y-4"
    >
      <div className="space-y-2">
        <Label htmlFor="report-invoice">Invoice</Label>
        <Controller
          control={form.control}
          name="id"
          render={({ field }) => (
            <Select
              value={field.value === 0 ? "" : String(field.value)}
              onValueChange={(value) => field.onChange(Number(value))}
            >
              <SelectTrigger id="report-invoice">
                <SelectValue placeholder="Select an invoice" />
              </SelectTrigger>
              <SelectContent>
                {invoices.data.map((invoice) => (
                  <SelectItem key={invoice.id} value={String(invoice.id)}>
                    {invoice.invoiceNumber} · {invoice.patientName} · {formatMoney(invoice.totalPaise)}
                  </SelectItem>
                ))}
              </SelectContent>
            </Select>
          )}
        />
        <FieldError message={form.formState.errors.id?.message} />
      </div>
      <SubmitButton mutation={mutation} label="Generate invoice" />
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
        <ControlledDatePicker id="report-date" control={form.control} name="date" empty="" maxDate="today" />
        <FieldError message={form.formState.errors.date?.message} />
      </div>
      <SubmitButton mutation={mutation} label="Generate daily report" />
    </form>
  );
}

export function DayBookReportForm({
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
        <Label htmlFor="day-book-report-date">Business date</Label>
        <ControlledDatePicker id="day-book-report-date" control={form.control} name="date" empty="" maxDate="today" />
        <FieldError message={form.formState.errors.date?.message} />
      </div>
      <SubmitButton mutation={mutation} label="Generate Day Book" />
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

export function PayrollSummaryReportForm({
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
        <Label htmlFor="payroll-summary-month">Month</Label>
        <Input id="payroll-summary-month" type="month" {...form.register("month")} />
        <FieldError message={form.formState.errors.month?.message} />
      </div>
      <SubmitButton mutation={mutation} label="Generate payroll summary" />
    </form>
  );
}

export function PayslipReportForm({
  mutation,
}: {
  mutation: UseMutationResult<string, Error, PayslipInput, unknown>;
}) {
  const staff = useStaff();
  const form = useForm<PayslipInput>({
    resolver: zodResolver(payslipSchema),
    defaultValues: { staffId: 0, month: currentMonth },
  });

  if (staff.isPending) return <Skeleton className="h-24 w-full" />;
  if (staff.isError) return <p className="text-sm text-destructive">{staff.error.message}</p>;
  if (staff.data.length === 0) {
    return <p className="text-sm text-muted-foreground">Add staff before generating payslips.</p>;
  }

  return (
    <form onSubmit={form.handleSubmit((values) => mutation.mutate(values))} className="space-y-4">
      <div className="space-y-2">
        <Label htmlFor="payslip-report-staff">Staff member</Label>
        <Controller
          control={form.control}
          name="staffId"
          render={({ field }) => (
            <Select
              value={field.value === 0 ? "" : String(field.value)}
              onValueChange={(value) => field.onChange(Number(value))}
            >
              <SelectTrigger id="payslip-report-staff">
                <SelectValue placeholder="Select staff" />
              </SelectTrigger>
              <SelectContent>
                {staff.data.map((member) => (
                  <SelectItem key={member.id} value={String(member.id)}>
                    {member.name}
                    {member.active ? "" : " (inactive)"}
                  </SelectItem>
                ))}
              </SelectContent>
            </Select>
          )}
        />
        <FieldError message={form.formState.errors.staffId?.message} />
      </div>
      <div className="space-y-2">
        <Label htmlFor="payslip-report-month">Month</Label>
        <Input id="payslip-report-month" type="month" {...form.register("month")} />
        <FieldError message={form.formState.errors.month?.message} />
      </div>
      <SubmitButton mutation={mutation} label="Generate payslip" />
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
          <ControlledDatePicker id={`${label}-start`} control={form.control} name="startDate" empty="" maxDate="today" />
          <FieldError message={form.formState.errors.startDate?.message} />
        </div>
        <div className="space-y-2">
          <Label htmlFor={`${label}-end`}>To</Label>
          <ControlledDatePicker id={`${label}-end`} control={form.control} name="endDate" empty="" maxDate="today" />
          <FieldError message={form.formState.errors.endDate?.message} />
        </div>
      </div>
      <SubmitButton mutation={mutation} label={label} />
    </form>
  );
}

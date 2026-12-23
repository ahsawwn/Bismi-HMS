import { format, startOfMonth } from "date-fns";
import {
  Banknote, BookOpen, CalendarDays, CalendarRange, Clock4, FileText, History, Moon, Receipt, Stethoscope, UserRound,
} from "lucide-react";

import { DiscrepancyPanel } from "@/features/pharmacy/night/components/DiscrepancyPanel";

import { PageHeader } from "@/shared/components/layout/PageHeader";
import { ReportCard, type ReportDefinition } from "./components/ReportCard";
import {
  DailyReportForm,
  DayBookReportForm,
  InvoiceReportForm,
  MonthlyReportForm,
  PayslipReportForm,
  PayrollSummaryReportForm,
  RangeReportForm,
  ShiftReportForm,
} from "./components/ReportForms";
import {
  useGenerateDailyReport,
  useGenerateDayBookReport,
  useGenerateDoctorReport,
  useGenerateExpenseReport,
  useGenerateInvoiceReport,
  useGenerateMonthlyReport,
  useGenerateNightReport,
  useGeneratePayslipReport,
  useGeneratePayrollSummaryReport,
  useGenerateShiftHistoryReport,
  useGenerateShiftReport,
} from "./hooks/useReports";
import { PageContainer } from "@/shared/components/layout/PageContainer";

const REPORTS = {
  shift: { icon: Clock4, title: "Shift close", description: "Cash reconciliation, visits and shift expenses for one shift." },
  daily: { icon: CalendarDays, title: "Daily", description: "A complete snapshot of one business day." },
  "day-book": { icon: BookOpen, title: "Day Book", description: "Daily cash summary with totals and signature lines." },
  monthly: { icon: CalendarRange, title: "Monthly", description: "Daily breakdown, categories and doctor rankings for a month." },
  "payroll-summary": { icon: Banknote, title: "Payroll summary", description: "All salary payments made in one month." },
  payslip: { icon: UserRound, title: "Payslip", description: "One staff member's salary payment record for a month." },
  doctors: { icon: Stethoscope, title: "Doctor performance", description: "Visits and revenue grouped by doctor over a date range." },
  expenses: { icon: Receipt, title: "Expenses", description: "Every expense in a date range, grouped by category." },
  invoice: { icon: FileText, title: "Invoice", description: "Reprint a completed patient invoice with hospital letterhead." },
  "night-pharmacy": {
    icon: Moon,
    wide: true,
    title: "Night pharmacy",
    description: "Cycles restocked, dispensed, returned and discarded, with the discrepancy check. Pick one day for a daily summary or a whole month for a monthly one.",
  },
  "shift-history": {
    icon: History,
    title: "Shift history",
    description: "Every staff shift in a range: open and close times, worked hours, pauses and late openings. Pick a week or a month.",
  },
} satisfies Record<string, ReportDefinition>;

export default function ReportsPage() {
  const shift = useGenerateShiftReport();
  const daily = useGenerateDailyReport();
  const dayBook = useGenerateDayBookReport();
  const monthly = useGenerateMonthlyReport();
  const payrollSummary = useGeneratePayrollSummaryReport();
  const payslip = useGeneratePayslipReport();
  const doctors = useGenerateDoctorReport();
  const expenses = useGenerateExpenseReport();
  const invoice = useGenerateInvoiceReport();
  const night = useGenerateNightReport();
  const shiftHistory = useGenerateShiftHistoryReport();
  const monthStart = format(startOfMonth(new Date()), "yyyy-MM-dd");
  const today = format(new Date(), "yyyy-MM-dd");

  return (
    <PageContainer max="full">
      <PageHeader
        title="Reports"
        description="Generate PDF reports and open them in your default viewer."
      />
      <ul className="grid gap-4 sm:grid-cols-2 lg:grid-cols-3 2xl:grid-cols-4">
        <ReportCard report={REPORTS.shift}>
          <ShiftReportForm mutation={shift} />
        </ReportCard>
        <ReportCard report={REPORTS.daily}>
          <DailyReportForm mutation={daily} />
        </ReportCard>
        <ReportCard report={REPORTS["day-book"]}>
          <DayBookReportForm mutation={dayBook} />
        </ReportCard>
        <ReportCard report={REPORTS.monthly}>
          <MonthlyReportForm mutation={monthly} />
        </ReportCard>
        <ReportCard report={REPORTS["payroll-summary"]}>
          <PayrollSummaryReportForm mutation={payrollSummary} />
        </ReportCard>
        <ReportCard report={REPORTS.payslip}>
          <PayslipReportForm mutation={payslip} />
        </ReportCard>
        <ReportCard report={REPORTS.doctors}>
          <RangeReportForm mutation={doctors} label="Generate doctor report" />
        </ReportCard>
        <ReportCard report={REPORTS.expenses}>
          <RangeReportForm mutation={expenses} label="Generate expense report" />
        </ReportCard>
        <ReportCard report={REPORTS.invoice}>
          <InvoiceReportForm mutation={invoice} />
        </ReportCard>
        <ReportCard report={REPORTS["night-pharmacy"]}>
          <RangeReportForm mutation={night} label="Generate night pharmacy report" />
          <DiscrepancyPanel from={monthStart} to={today} />
        </ReportCard>
        <ReportCard report={REPORTS["shift-history"]}>
          <RangeReportForm mutation={shiftHistory} label="Generate shift history" />
        </ReportCard>
      </ul>
    </PageContainer>
  );
}

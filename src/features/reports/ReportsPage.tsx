import type { ReactNode } from "react";
import { FileText } from "lucide-react";

import { PageHeader } from "@/shared/components/layout/PageHeader";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/shared/components/ui/card";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/shared/components/ui/tabs";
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
  useGeneratePayslipReport,
  useGeneratePayrollSummaryReport,
  useGenerateShiftReport,
} from "./hooks/useReports";
import { PageContainer } from "@/shared/components/layout/PageContainer";

const tabs = [
  { value: "shift", title: "Shift close", description: "Cash reconciliation, visits and shift expenses for one shift." },
  { value: "daily", title: "Daily", description: "A complete snapshot of one business day." },
  { value: "day-book", title: "Day Book", description: "Daily cash summary with totals and signature lines." },
  { value: "monthly", title: "Monthly", description: "Daily breakdown, categories and doctor rankings for a month." },
  { value: "payroll-summary", title: "Payroll summary", description: "All salary payments made in one month." },
  { value: "payslip", title: "Payslip", description: "One staff member's salary payment record for a month." },
  { value: "doctors", title: "Doctor performance", description: "Visits and revenue grouped by doctor over a date range." },
  { value: "expenses", title: "Expenses", description: "Every expense in a date range, grouped by category." },
  { value: "invoice", title: "Invoice", description: "Reprint a completed patient invoice with hospital letterhead." },
];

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

  return (
    <PageContainer max="full">
      <PageHeader
        title="Reports"
        description="Generate PDF reports and open them in your default viewer."
      />
      <Tabs defaultValue="shift">
        <TabsList className="flex h-auto flex-wrap gap-1">
          {tabs.map((tab) => (
            <TabsTrigger key={tab.value} value={tab.value}>{tab.title}</TabsTrigger>
          ))}
        </TabsList>

        <TabsContent value="shift">
          <ReportCard tab={tabs[0]}>
            <ShiftReportForm mutation={shift} />
          </ReportCard>
        </TabsContent>
        <TabsContent value="daily">
          <ReportCard tab={tabs[1]}>
            <DailyReportForm mutation={daily} />
          </ReportCard>
        </TabsContent>
        <TabsContent value="day-book">
          <ReportCard tab={tabs[2]}>
            <DayBookReportForm mutation={dayBook} />
          </ReportCard>
        </TabsContent>
        <TabsContent value="monthly">
          <ReportCard tab={tabs[3]}>
            <MonthlyReportForm mutation={monthly} />
          </ReportCard>
        </TabsContent>
        <TabsContent value="payroll-summary">
          <ReportCard tab={tabs[4]}>
            <PayrollSummaryReportForm mutation={payrollSummary} />
          </ReportCard>
        </TabsContent>
        <TabsContent value="payslip">
          <ReportCard tab={tabs[5]}>
            <PayslipReportForm mutation={payslip} />
          </ReportCard>
        </TabsContent>
        <TabsContent value="doctors">
          <ReportCard tab={tabs[6]}>
            <RangeReportForm mutation={doctors} label="Generate doctor report" />
          </ReportCard>
        </TabsContent>
        <TabsContent value="expenses">
          <ReportCard tab={tabs[7]}>
            <RangeReportForm mutation={expenses} label="Generate expense report" />
          </ReportCard>
        </TabsContent>
        <TabsContent value="invoice">
          <ReportCard tab={tabs[8]}>
            <InvoiceReportForm mutation={invoice} />
          </ReportCard>
        </TabsContent>
      </Tabs>
    </PageContainer>
  );
}

function ReportCard({
  tab,
  children,
}: {
  tab: { title: string; description: string };
  children: ReactNode;
}) {
  return (
    <Card className="max-w-2xl">
      <CardHeader>
        <CardTitle className="flex items-center gap-2">
          <FileText className="size-4 text-muted-foreground" aria-hidden="true" />
          {tab.title}
        </CardTitle>
        <CardDescription>{tab.description}</CardDescription>
      </CardHeader>
      <CardContent>{children}</CardContent>
    </Card>
  );
}

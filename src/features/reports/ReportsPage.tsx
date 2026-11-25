import type { ReactNode } from "react";
import { FileText } from "lucide-react";

import { PageHeader } from "@/shared/components/layout/PageHeader";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/shared/components/ui/card";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/shared/components/ui/tabs";
import {
  DailyReportForm,
  MonthlyReportForm,
  RangeReportForm,
  ShiftReportForm,
} from "./components/ReportForms";
import {
  useGenerateDailyReport,
  useGenerateDoctorReport,
  useGenerateExpenseReport,
  useGenerateMonthlyReport,
  useGenerateShiftReport,
} from "./hooks/useReports";

const tabs = [
  { value: "shift", title: "Shift close", description: "Cash reconciliation, visits and shift expenses for one shift." },
  { value: "daily", title: "Daily", description: "A complete snapshot of one business day." },
  { value: "monthly", title: "Monthly", description: "Daily breakdown, categories and doctor rankings for a month." },
  { value: "doctors", title: "Doctor performance", description: "Visits and revenue grouped by doctor over a date range." },
  { value: "expenses", title: "Expenses", description: "Every expense in a date range, grouped by category." },
];

export default function ReportsPage() {
  const shift = useGenerateShiftReport();
  const daily = useGenerateDailyReport();
  const monthly = useGenerateMonthlyReport();
  const doctors = useGenerateDoctorReport();
  const expenses = useGenerateExpenseReport();

  return (
    <div className="space-y-6">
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
        <TabsContent value="monthly">
          <ReportCard tab={tabs[2]}>
            <MonthlyReportForm mutation={monthly} />
          </ReportCard>
        </TabsContent>
        <TabsContent value="doctors">
          <ReportCard tab={tabs[3]}>
            <RangeReportForm mutation={doctors} label="Generate doctor report" />
          </ReportCard>
        </TabsContent>
        <TabsContent value="expenses">
          <ReportCard tab={tabs[4]}>
            <RangeReportForm mutation={expenses} label="Generate expense report" />
          </ReportCard>
        </TabsContent>
      </Tabs>
    </div>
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

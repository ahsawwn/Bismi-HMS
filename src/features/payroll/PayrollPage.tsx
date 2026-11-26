import { PageHeader } from "@/shared/components/layout/PageHeader";
import { PayrollTable } from "./components/PayrollTable";

export default function PayrollPage() {
  return (
    <div className="space-y-6">
      <PageHeader
        title="Payroll"
        description="Record one monthly salary payment per staff member."
      />
      <PayrollTable />
    </div>
  );
}

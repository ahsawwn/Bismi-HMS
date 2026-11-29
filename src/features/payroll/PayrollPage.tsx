import { PageHeader } from "@/shared/components/layout/PageHeader";
import { PayrollTable } from "./components/PayrollTable";
import { PageContainer } from "@/shared/components/layout/PageContainer";

export default function PayrollPage() {
  return (
    <PageContainer max="wide">
      <PageHeader
        title="Payroll"
        description="Record one monthly salary payment per staff member."
      />
      <PayrollTable />
    </PageContainer>
  );
}

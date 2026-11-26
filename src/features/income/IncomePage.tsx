import { PageHeader } from "@/shared/components/layout/PageHeader";
import { IncomeTable } from "./components/IncomeTable";

export default function IncomePage() {
  return (
    <div className="space-y-6">
      <PageHeader
        title="Income"
        description="Track donations, grants, canteen sales and other non-patient income."
      />
      <IncomeTable />
    </div>
  );
}

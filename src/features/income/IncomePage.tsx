import { PageHeader } from "@/shared/components/layout/PageHeader";
import { AddIncomeDialog } from "./components/AddIncomeDialog";
import { IncomeTable } from "./components/IncomeTable";
import { PageContainer } from "@/shared/components/layout/PageContainer";

export default function IncomePage() {
  return (
    <PageContainer max="wide">
      <PageHeader
        title="Income"
        description="Track donations, grants, canteen sales and other non-patient income."
        action={<AddIncomeDialog />}
      />
      <IncomeTable />
    </PageContainer>
  );
}

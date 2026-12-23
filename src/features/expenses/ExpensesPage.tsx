import { PageHeader } from "@/shared/components/layout/PageHeader";
import { AddExpenseDialog } from "./components/AddExpenseDialog";
import { ExpenseTable } from "./components/ExpenseTable";
import { PageContainer } from "@/shared/components/layout/PageContainer";

export default function ExpensesPage() {
  return (
    <PageContainer max="wide">
      <PageHeader
        title="Expenses"
        description="Record and review daily hospital spending."
        action={<AddExpenseDialog />}
      />
      <ExpenseTable />
    </PageContainer>
  );
}

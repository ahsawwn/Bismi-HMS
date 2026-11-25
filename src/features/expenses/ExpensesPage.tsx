import { PageHeader } from "@/shared/components/layout/PageHeader";
import { ExpenseTable } from "./components/ExpenseTable";

export default function ExpensesPage() {
  return (
    <div className="space-y-6">
      <PageHeader
        title="Expenses"
        description="Record and review daily hospital spending."
      />
      <ExpenseTable />
    </div>
  );
}

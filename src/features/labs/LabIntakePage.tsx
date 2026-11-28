import { PageHeader } from "@/shared/components/layout/PageHeader";
import { LabIntakeForm } from "./components/lab-intake/LabIntakeForm";

export default function LabIntakePage() {
  return (
    <div className="space-y-6">
      <PageHeader
        title="New lab patient"
        description="Register a walk-in, choose tests, and send the billing handoff to reception. No prices are shown here."
      />
      <LabIntakeForm />
    </div>
  );
}

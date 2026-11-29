import { PageHeader } from "@/shared/components/layout/PageHeader";
import { LabIntakeForm } from "./components/lab-intake/LabIntakeForm";
import { PageContainer } from "@/shared/components/layout/PageContainer";

export default function LabIntakePage() {
  return (
    <PageContainer max="narrow">
      <PageHeader
        title="New lab patient"
        description="Register a walk-in, choose tests, and send the billing handoff to reception. No prices are shown here."
      />
      <LabIntakeForm />
    </PageContainer>
  );
}

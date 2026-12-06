import { useState } from "react";
import { Printer } from "lucide-react";
import { toast } from "sonner";

import { Button } from "@/shared/components/ui/button";
import { toIsoDate } from "@/shared/components/ui/date-picker";
import { printPatientStatement } from "../api/patientBillingApi";

/** A4 statement for the filter's date range (all time when a bound is blank). */
export function StatementButton({
  patientId, from, to, variant = "outline",
}: {
  patientId: number;
  from: string | null;
  to: string | null;
  variant?: "outline" | "default";
}) {
  const [printing, setPrinting] = useState(false);

  async function print() {
    setPrinting(true);
    try {
      await printPatientStatement(patientId, from ?? "2000-01-01", to ?? toIsoDate(new Date()));
    } catch (error) {
      toast.error(error instanceof Error ? error.message : "Could not open the statement");
    } finally {
      setPrinting(false);
    }
  }

  return (
    <Button size="sm" variant={variant} loading={printing} onClick={() => void print()}>
      <Printer /> Print statement
    </Button>
  );
}

import { useState } from "react";
import { Printer } from "lucide-react";
import { toast } from "sonner";

import { Button } from "@/shared/components/ui/button";
import { printIvSlip } from "../api/ivSlipApi";

/** One combined 80mm slip with every IV order on the visit. */
export function PrintIvSlipButton({
  visitId,
  count,
  variant = "outline",
}: {
  visitId: number;
  count: number;
  variant?: "outline" | "default";
}) {
  const [printing, setPrinting] = useState(false);

  async function print() {
    setPrinting(true);
    try {
      await printIvSlip(visitId);
      toast.success("IV slip sent to the printer");
    } catch (error) {
      toast.error(error instanceof Error ? error.message : "Could not print the IV slip");
    } finally {
      setPrinting(false);
    }
  }

  return (
    <Button size="sm" variant={variant} onClick={() => void print()} loading={printing}>
      <Printer /> {count > 1 ? `Print IV slip (${count} IVs, 80mm)` : "Print IV slip (80mm)"}
    </Button>
  );
}

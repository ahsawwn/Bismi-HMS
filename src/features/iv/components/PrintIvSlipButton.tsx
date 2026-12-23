import { useState } from "react";
import { Printer } from "lucide-react";
import { toast } from "sonner";
import { useNavigate } from "react-router-dom";

import { Button } from "@/shared/components/ui/button";
import { printErrorToast } from "@/shared/lib/printError";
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
  const navigate = useNavigate();

  async function print() {
    setPrinting(true);
    try {
      await printIvSlip(visitId);
      toast.success("IV slip sent to the printer");
    } catch (error) {
      printErrorToast(error, navigate);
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

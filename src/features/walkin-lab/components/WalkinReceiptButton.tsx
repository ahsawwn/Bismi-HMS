import { useState } from "react";
import { Printer } from "lucide-react";
import { toast } from "sonner";
import { useNavigate } from "react-router-dom";

import { Button } from "@/shared/components/ui/button";
import { printErrorToast } from "@/shared/lib/printError";
import { printWalkinReceipt } from "../api/walkinLabApi";

/** Visit page: a lab-phone walk-in is billed here, then its 80mm receipt is printed. */
export function WalkinReceiptButton({ visitId }: { visitId: number }) {
  const [printing, setPrinting] = useState(false);
  const navigate = useNavigate();

  async function print() {
    setPrinting(true);
    try {
      await printWalkinReceipt(visitId);
      toast.success("Walk-in lab receipt sent to the printer");
    } catch (error) {
      printErrorToast(error, navigate);
    } finally {
      setPrinting(false);
    }
  }

  return (
    <Button size="sm" variant="outline" onClick={() => void print()} loading={printing}>
      <Printer /> Print walk-in receipt (80mm)
    </Button>
  );
}

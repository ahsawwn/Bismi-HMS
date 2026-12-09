import { useState } from "react";
import { Printer } from "lucide-react";
import { toast } from "sonner";

import { Button } from "@/shared/components/ui/button";
import { printWalkinReceipt } from "../api/walkinLabApi";

/** Visit page: a lab-phone walk-in is billed here, then its 80mm receipt is printed. */
export function WalkinReceiptButton({ visitId }: { visitId: number }) {
  const [printing, setPrinting] = useState(false);

  async function print() {
    setPrinting(true);
    try {
      await printWalkinReceipt(visitId);
      toast.success("Walk-in lab receipt sent to the printer");
    } catch (error) {
      toast.error(error instanceof Error ? error.message : "Could not print the receipt");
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

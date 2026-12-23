import { Wallet } from "lucide-react";

import { useAuth } from "@/features/auth/providers/AuthProvider";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { useCashierShift } from "../hooks/useShiftOversight";
import { cashierName, utcClock } from "./AdminNoShiftBanner";

/** "Cashier: Sana (shift opened at 8:02 AM)": whose drawer payments taken here go to. */
export function CashierCard() {
  const { user } = useAuth();
  const cashier = useCashierShift();

  return (
    <div className="flex items-center gap-2 rounded-xl border border-border/60 bg-card p-5 text-sm shadow-card">
      <Wallet className="size-4 shrink-0 text-muted-foreground" aria-hidden="true" />
      {cashier.isPending ? (
        <Skeleton className="h-4 w-56" />
      ) : cashier.isError ? (
        <span className="text-destructive">Could not load the cashier: {cashier.error.message}</span>
      ) : cashier.data ? (
        <span>
          Cashier:{" "}
          <span className="font-medium">
            {cashier.data.own ? `${user?.fullName ?? cashierName(cashier.data)} (you)` : cashierName(cashier.data)}
          </span>{" "}
          <span className="text-muted-foreground">
            (shift opened at <span className="tabular">{utcClock(cashier.data.openedAt)}</span>)
          </span>
        </span>
      ) : (
        <span className="text-muted-foreground">No cashier shift open — payments cannot be recorded.</span>
      )}
    </div>
  );
}

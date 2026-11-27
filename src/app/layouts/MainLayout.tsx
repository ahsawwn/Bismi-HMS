import { Outlet } from "react-router-dom";
import { RefreshCw } from "lucide-react";

import { OpenShiftGate, OpenShiftGateSkeleton } from "@/features/shifts/components/OpenShiftGate";
import { ShiftBar } from "@/features/shifts/components/ShiftBar";
import { useActiveShift } from "@/features/shifts/hooks/useShifts";
import { Button } from "@/shared/components/ui/button";
import { BottomNav } from "./BottomNav";
import { Sidebar } from "./Sidebar";

export function MainLayout() {
  const activeShift = useActiveShift();

  if (activeShift.isPending) return <OpenShiftGateSkeleton />;

  if (activeShift.isError) {
    return (
      <div className="flex min-h-screen flex-col items-center justify-center gap-4 p-6 text-center">
        <p className="text-sm text-muted-foreground">{activeShift.error.message}</p>
        <Button variant="outline" onClick={() => activeShift.refetch()}>
          <RefreshCw /> Try again
        </Button>
      </div>
    );
  }

  if (!activeShift.data) return <OpenShiftGate />;

  return (
    <div className="flex h-dvh overflow-hidden bg-background text-foreground">
      <div className="hidden md:flex">
        <Sidebar />
      </div>
      <main className="flex-1 overflow-y-auto pb-16 md:pb-0">
        <div className="mx-auto max-w-6xl p-4 md:p-6 lg:p-8">
          <ShiftBar shift={activeShift.data} />
          <Outlet />
        </div>
      </main>
      <BottomNav />
    </div>
  );
}

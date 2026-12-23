import { Suspense } from "react";
import { Outlet } from "react-router-dom";
import { Clock4, RefreshCw } from "lucide-react";

import { useAuth } from "@/features/auth/providers/AuthProvider";
import { canAccess, SHIFT_ROLES } from "@/features/auth/lib/roles";
import { ChangeServerLink } from "@/features/connect/components/ChangeServerLink";
import { AdminNoShiftBanner } from "@/features/shifts/components/AdminNoShiftBanner";
import { OpenShiftGate, OpenShiftGateSkeleton } from "@/features/shifts/components/OpenShiftGate";
import { PausedShiftBanner } from "@/features/shifts/components/PausedShiftBanner";
import { ShiftBar } from "@/features/shifts/components/ShiftBar";
import { ShiftRecoveryScreen } from "@/features/shifts/components/recovery/ShiftRecoveryScreen";
import { useCurrentShift } from "@/features/shifts/hooks/useShifts";
import { UpdateBanner } from "@/features/updates/components/UpdateBanner";
import { RouteSkeleton } from "@/shared/components/layout/RouteSkeleton";
import { Button } from "@/shared/components/ui/button";
import { cn } from "@/shared/lib/utils";
import { BottomNav, hasBottomNav } from "./BottomNav";
import { MobileHeader } from "./MobileHeader";
import { Sidebar } from "./Sidebar";

export function MainLayout() {
  const shift = useCurrentShift();
  const { user } = useAuth();

  if (shift.isPending) return <OpenShiftGateSkeleton />;

  if (shift.isError) {
    return (
      <div className="flex min-h-dvh flex-col items-center justify-center gap-4 p-6 text-center">
        <p className="text-sm text-muted-foreground">{shift.error.message}</p>
        <Button variant="outline" onClick={() => shift.refetch()}>
          <RefreshCw /> Try again
        </Button>
        <ChangeServerLink />
      </div>
    );
  }

  // Own shift open but nobody working in it (state from the server, the same
  // predicate open_shift refuses with): resume or close before anything else.
  if (shift.data?.own && shift.data.state === "orphaned") {
    return <ShiftRecoveryScreen shift={shift.data} />;
  }

  // Shift holders (desk, pharmacy, finance) work in their own shifts: no shift
  // of theirs means the gate, whoever else is on duty. Admins alone browse
  // without one (amber banner; the server still gates money). Clinical roles
  // follow the hospital's open shift and only wait when nobody has one.
  const adminBrowsing = !shift.data && user?.role === "admin";
  if (!shift.data && !adminBrowsing) {
    if (canAccess(user?.role, SHIFT_ROLES)) return <OpenShiftGate />;
    return (
      <div className="flex min-h-dvh items-center justify-center bg-muted/40 p-6">
        <div className="w-full max-w-sm space-y-4 rounded-xl border bg-card p-8 text-center">
          <div className="mx-auto w-fit rounded-full bg-primary/10 p-4 text-primary">
            <Clock4 className="size-7" aria-hidden="true" />
          </div>
          <div className="space-y-1">
            <h1 className="text-lg font-semibold">Waiting for a shift</h1>
            <p className="text-sm text-muted-foreground">
              Ask reception to open today's shift, then refresh this page.
            </p>
          </div>
          <Button variant="outline" onClick={() => shift.refetch()} disabled={shift.isFetching}>
            <RefreshCw /> Refresh
          </Button>
        </div>
      </div>
    );
  }

  return (
    <div className="flex h-dvh overflow-hidden bg-background text-foreground">
      <div className="hidden md:flex">
        <Sidebar />
      </div>
      <main
        className={cn(
          "sidebar-scroll flex-1 overflow-y-auto",
          hasBottomNav(user?.role) && "pb-[calc(3.5rem+env(safe-area-inset-bottom))] md:pb-0",
        )}
      >
        <MobileHeader />
        <div className="p-4 md:p-6 2xl:p-8">
          <UpdateBanner />
          {shift.data ? (
            <>
              {shift.data.own && shift.data.status === "paused" && (
                <PausedShiftBanner shift={shift.data} />
              )}
              <ShiftBar shift={shift.data} />
            </>
          ) : (
            <AdminNoShiftBanner />
          )}
          <Suspense fallback={<RouteSkeleton />}>
            <Outlet />
          </Suspense>
        </div>
      </main>
      <BottomNav />
    </div>
  );
}

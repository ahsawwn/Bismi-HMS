import { Clock4 } from "lucide-react";

import { Skeleton } from "@/shared/components/ui/skeleton";
import { OpenShiftForm } from "./OpenShiftForm";

export function OpenShiftGate() {
  return (
    <div className="flex min-h-dvh items-center justify-center bg-muted/40 p-4 sm:p-6">
      <div className="w-full max-w-md space-y-6 rounded-xl border bg-card p-6 shadow-card sm:p-8 short:space-y-4 short:p-6">
        <div className="flex flex-col items-center gap-3 text-center">
          <div className="rounded-full bg-primary/10 p-4 text-primary">
            <Clock4 className="size-7" aria-hidden="true" />
          </div>
          <div className="space-y-1">
            <h1 className="text-xl font-semibold">Open a shift to continue</h1>
            <p className="text-sm text-muted-foreground">
              All visits and expenses belong to one active shift.
            </p>
          </div>
        </div>
        <OpenShiftForm />
      </div>
    </div>
  );
}

export function OpenShiftGateSkeleton() {
  return (
    <div className="flex min-h-dvh items-center justify-center p-6">
      <div className="w-full max-w-md space-y-4 rounded-xl border p-8">
        <Skeleton className="mx-auto size-12 rounded-full" />
        <Skeleton className="mx-auto h-6 w-56" />
        <Skeleton className="mx-auto h-4 w-72" />
        <Skeleton className="h-10 w-full" />
        <Skeleton className="h-10 w-full" />
        <Skeleton className="h-10 w-full" />
      </div>
    </div>
  );
}

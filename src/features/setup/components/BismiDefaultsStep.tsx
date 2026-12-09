import { useState } from "react";

import { Alert, AlertDescription, AlertTitle } from "@/shared/components/ui/alert";
import { Button } from "@/shared/components/ui/button";
import { Checkbox } from "@/shared/components/ui/checkbox";
import { Label } from "@/shared/components/ui/label";
import { Skeleton } from "@/shared/components/ui/skeleton";
import type { SeedPreviewItem, SeedStatus } from "../schemas/seedSchema";

interface BismiDefaultsStepProps {
  status: SeedStatus | undefined;
  loading: boolean;
  seeding: boolean;
  /** Set after a failed seed: offers Retry or Skip. */
  error: Error | null;
  onLoad: () => void;
  onSkip: () => void;
}

function PreviewGroup({ title, items }: { title: string; items: SeedPreviewItem[] }) {
  return (
    <div className="space-y-1">
      <p className="text-xs font-medium uppercase tracking-wide text-muted-foreground">
        {items.length} {title}
      </p>
      <ul className="space-y-0.5 text-sm">
        {items.map((item) => (
          <li key={item.name} className="flex justify-between gap-3">
            <span className="truncate">{item.name}</span>
            <span className="shrink-0 text-muted-foreground">{item.detail}</span>
          </li>
        ))}
      </ul>
    </div>
  );
}

/** Setup wizard step 2: optionally load the hospital's real staff and wards. */
export function BismiDefaultsStep({ status, loading, seeding, error, onLoad, onSkip }: BismiDefaultsStepProps) {
  const [load, setLoad] = useState(true);
  if (loading) return <Skeleton className="h-72 w-full" />;
  if (!status) {
    return (
      <div className="space-y-4">
        <Alert variant="destructive">
          <AlertTitle>Could not read the defaults</AlertTitle>
          <AlertDescription>{error?.message ?? "Unknown error"}</AlertDescription>
        </Alert>
        <Button variant="outline" className="w-full" onClick={onSkip}>
          Skip and continue without defaults
        </Button>
      </div>
    );
  }

  const { preview } = status;
  return (
    <div className="space-y-5">
      <div className="flex items-start gap-3 rounded-lg border p-3">
        <Checkbox id="load-defaults" checked={load} onCheckedChange={(value) => setLoad(value === true)} disabled={seeding} />
        <Label htmlFor="load-defaults" className="leading-snug">
          Load Bismi Complex Hospital staff, doctors, wards, and beds
        </Label>
      </div>

      {load && (
        <div className="space-y-4 rounded-lg border bg-muted/30 p-4">
          <PreviewGroup title="doctors" items={preview.doctors} />
          <PreviewGroup title="staff" items={preview.staff} />
          <PreviewGroup title={`wards, ${preview.totalBeds} beds total`} items={preview.wards} />
          <p className="text-xs text-muted-foreground">
            Every account gets the password <span className="font-mono font-medium text-foreground">{preview.defaultPassword}</span> and
            must change it at first sign-in. Salaries and phone numbers stay blank for you to fill in.
          </p>
        </div>
      )}

      {error && (
        <Alert variant="destructive">
          <AlertTitle>Could not load the defaults</AlertTitle>
          <AlertDescription>{error.message}</AlertDescription>
        </Alert>
      )}

      {error ? (
        <div className="flex flex-col gap-2">
          {status.canLoad && (
            <Button className="w-full" onClick={onLoad} loading={seeding}>
              Retry
            </Button>
          )}
          <Button variant="outline" className="w-full" onClick={onSkip} disabled={seeding}>
            Skip and continue without defaults
          </Button>
        </div>
      ) : (
        <Button className="w-full" onClick={load ? onLoad : onSkip} loading={seeding}>
          {seeding ? "Creating accounts…" : load ? "Load defaults and finish" : "Finish setup"}
        </Button>
      )}
    </div>
  );
}

import { useState } from "react";
import { Link } from "react-router-dom";
import { Droplets, Inbox } from "lucide-react";

import { EmptyState } from "@/shared/components/layout/EmptyState";
import { Button } from "@/shared/components/ui/button";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { Card, CardContent } from "@/shared/components/ui/card";
import { usePendingIvRecordings } from "../hooks/useIv";
import type { IvRecording } from "../schemas/ivSchema";
import { ConvertIvDialog } from "./ConvertIvDialog";

export function IvPendingPanel({ canManage }: { canManage: boolean }) {
  const pending = usePendingIvRecordings(canManage);
  const [converting, setConverting] = useState<IvRecording | null>(null);

  if (!canManage) return null;
  if (pending.isPending) return <Skeleton className="h-32 w-full rounded-xl" />;
  if (pending.isError) {
    return <p className="text-sm text-destructive">{pending.error.message}</p>;
  }
  if (pending.data?.length === 0) {
    return (
      <EmptyState
        icon={Inbox}
        title="No pending IV admissions"
        description="Doctor-recorded IV medication that needs a bed appears here."
      />
    );
  }

  return (
    <div className="space-y-3">
      {pending.data?.map((item) => (
        <Card key={item.id}>
          <CardContent className="flex flex-wrap items-start justify-between gap-3">
            <div className="min-w-0 space-y-1">
              <p className="font-medium">{item.patientName}</p>
              <p className="text-sm">
                <Droplets className="mr-1 inline size-4 text-primary" />
                {item.medicineName}
                {item.dosage ? ` · ${item.dosage}` : ""}
                {item.frequency ? ` · ${item.frequency}` : ""}
              </p>
              <p className="text-xs text-muted-foreground">
                {item.doctorName} · visit #{item.visitId} · {item.createdAt}
              </p>
              {item.reason && <p className="text-sm text-muted-foreground">{item.reason}</p>}
              <Button variant="link" size="xs" asChild>
                <Link to={`/visits/${item.visitId}`}>Open visit</Link>
              </Button>
            </div>
            <Button size="sm" onClick={() => setConverting(item)}>
              Assign bed
            </Button>
          </CardContent>
        </Card>
      ))}
      {converting && (
        <ConvertIvDialog
          recording={converting}
          open
          onOpenChange={(open) => {
            if (!open) setConverting(null);
          }}
        />
      )}
    </div>
  );
}

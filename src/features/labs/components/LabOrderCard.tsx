import { useState } from "react";
import { format, parseISO } from "date-fns";
import { zodResolver } from "@hookform/resolvers/zod";
import { useForm } from "react-hook-form";
import { CheckCircle2, CircleDot } from "lucide-react";
import { toast } from "sonner";

import { canAccess, LAB_ROLES } from "@/features/auth/lib/roles";
import { useAuth } from "@/features/auth/providers/AuthProvider";
import { Badge } from "@/shared/components/ui/badge";
import { Button } from "@/shared/components/ui/button";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { Textarea } from "@/shared/components/ui/textarea";
import { isLabItemRefused, RefuseLabItemControl } from "./RefuseLabItemControl";
import { useRecordLabResult, useSetLabOrderStatus } from "../hooks/useLabs";
import {
  recordLabResultSchema,
  type LabOrder,
  type RecordLabResultInput,
} from "../schemas/labSchema";

export function LabOrderCard({ order }: { order: LabOrder }) {
  const [expanded, setExpanded] = useState(false);
  const setStatus = useSetLabOrderStatus();
  const record = useRecordLabResult();
  const { user } = useAuth();
  const canRefuse = canAccess(user?.role, LAB_ROLES);

  function changeStatus(status: "in_progress" | "completed" | "cancelled") {
    setStatus.mutate(
      { id: order.id, input: { status } },
      {
        onSuccess: () => toast.success(`Order marked ${status.replace("_", " ")}`),
        onError: (error) => toast.error(error.message),
      }
    );
  }

  return (
    <div className="space-y-3 rounded-md border p-3">
      <div className="flex flex-wrap items-center gap-2">
        <Badge variant={order.status === "completed" ? "default" : "outline"}>
          {order.status.replace("_", " ")}
        </Badge>
        <span className="text-sm font-medium">
          {format(parseISO(order.orderedAt), "dd MMM yyyy, h:mm a")}
        </span>
        {order.completedAt && (
          <span className="text-xs text-muted-foreground">
            Completed {format(parseISO(order.completedAt), "dd MMM, h:mm a")}
          </span>
        )}
        <Button
          size="sm"
          variant="ghost"
          className="ml-auto"
          onClick={() => setExpanded((value) => !value)}
        >
          {expanded ? "Hide details" : "View details"}
        </Button>
      </div>
      {order.notes && <p className="text-sm text-muted-foreground">{order.notes}</p>}
      <div className="flex flex-wrap items-center gap-2 text-sm">
        <span className="text-muted-foreground">{order.items.length} test(s)</span>
        {order.status === "ordered" && (
          <Button size="sm" variant="outline" onClick={() => changeStatus("in_progress")}>
            <CircleDot /> Mark in progress
          </Button>
        )}
        {(order.status === "ordered" || order.status === "in_progress") && (
          <Button size="sm" variant="outline" onClick={() => changeStatus("completed")}>
            <CheckCircle2 /> Complete
          </Button>
        )}
        {(order.status === "ordered" || order.status === "in_progress") && (
          <Button size="sm" variant="ghost" onClick={() => changeStatus("cancelled")}>
            Cancel order
          </Button>
        )}
      </div>
      {expanded && (
        <div className="space-y-3">
          {order.items.map((item) => (
            <ResultRow
              key={item.id}
              item={item}
              visitId={order.visitId}
              record={record}
              locked={order.status === "cancelled"}
              canRefuse={canRefuse}
            />
          ))}
        </div>
      )}
    </div>
  );
}

function ResultRow({
  item,
  visitId,
  record,
  locked,
  canRefuse,
}: {
  item: LabOrder["items"][number];
  visitId: number;
  record: ReturnType<typeof useRecordLabResult>;
  locked: boolean;
  canRefuse: boolean;
}) {
  const [editing, setEditing] = useState(false);
  const refused = isLabItemRefused(item);
  const readOnly = locked || refused;
  const form = useForm<RecordLabResultInput>({
    resolver: zodResolver(recordLabResultSchema),
    defaultValues: {
      resultValue: item.resultValue ?? "",
      resultNotes: item.resultNotes ?? "",
    },
  });

  function onSubmit(values: RecordLabResultInput) {
    record.mutate(
      {
        id: item.id,
        input: {
          resultValue: values.resultValue?.trim() || null,
          resultNotes: values.resultNotes?.trim() || null,
        },
      },
      {
        onSuccess: () => {
          toast.success("Result saved");
          setEditing(false);
        },
        onError: (error) => toast.error(error.message),
      }
    );
  }

  return (
    <div className="rounded-md border bg-muted/20 p-3">
      <div className="flex flex-wrap items-center justify-between gap-2">
        <span className="text-sm font-medium">{item.testName}</span>
        {refused ? (
          <RefuseLabItemControl
            item={item}
            visitId={visitId}
            locked={locked}
            canRefuse={canRefuse}
          />
        ) : (
          <div className="flex flex-wrap items-center gap-2">
            <Badge variant={item.completedAt ? "outline" : "secondary"}>
              {item.completedAt ? "Result entered" : "Pending"}
            </Badge>
            <RefuseLabItemControl
              item={item}
              visitId={visitId}
              locked={locked}
              canRefuse={canRefuse}
            />
          </div>
        )}
      </div>
      {item.resultValue && (
        <p className="mt-2 text-sm">
          <span className="text-muted-foreground">Result: </span>
          {item.resultValue}
        </p>
      )}
      {item.resultNotes && (
        <p className="mt-1 text-sm text-muted-foreground">{item.resultNotes}</p>
      )}
      {editing ? (
        <form onSubmit={form.handleSubmit(onSubmit)} className="mt-3 space-y-2">
          <div className="space-y-1">
            <Label htmlFor={`result-${item.id}`}>Result value</Label>
            <Input id={`result-${item.id}`} {...form.register("resultValue")} />
          </div>
          <div className="space-y-1">
            <Label htmlFor={`result-notes-${item.id}`}>Notes</Label>
            <Textarea id={`result-notes-${item.id}`} rows={2} {...form.register("resultNotes")} />
          </div>
          <div className="flex gap-2">
            <Button type="submit" size="sm" disabled={record.isPending || readOnly}>
              Save result
            </Button>
            <Button type="button" size="sm" variant="outline" onClick={() => setEditing(false)}>
              Cancel
            </Button>
          </div>
        </form>
      ) : (
        !readOnly && (
          <Button size="sm" variant="ghost" className="mt-2" onClick={() => setEditing(true)}>
            {item.resultValue ? "Edit result" : "Enter result"}
          </Button>
        )
      )}
    </div>
  );
}

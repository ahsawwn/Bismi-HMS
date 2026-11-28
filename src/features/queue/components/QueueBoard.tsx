import { Ticket } from "lucide-react";

import type { Role } from "@/features/auth/schemas/authSchema";
import { EmptyState } from "@/shared/components/layout/EmptyState";
import type { QueueGroup, VisitToken } from "../schemas/queueSchema";
import type { QueueMutationAction } from "../hooks/useQueueActions";
import { QueueGroupCard } from "./QueueGroupCard";

interface QueueBoardProps {
  groups: QueueGroup[];
  role: Role | undefined;
  busyId: number | null;
  onAction: (action: QueueMutationAction, token: VisitToken) => void;
}

export function QueueBoard({ groups, role, busyId, onAction }: QueueBoardProps) {
  if (groups.length === 0) {
    return (
      <EmptyState
        icon={Ticket}
        title="Queue is clear"
        description="Register a patient or change the business date to see another queue."
        className="m-5"
      />
    );
  }
  return (
    <div className="grid items-start gap-4 p-4 lg:grid-cols-2 xl:grid-cols-3">
      {groups.map((group) => (
        <QueueGroupCard
          key={group.doctorId}
          group={group}
          role={role}
          busyId={busyId}
          onAction={onAction}
        />
      ))}
    </div>
  );
}

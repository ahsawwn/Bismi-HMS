import type { ReactNode } from "react";
import { useNavigate } from "react-router-dom";
import { Ban, Check, ExternalLink, PhoneCall, Printer, RotateCcw, SkipForward } from "lucide-react";
import { toast } from "sonner";

import { canAccess, CONSULT_ROLES, DESK_ROLES } from "@/features/auth/lib/roles";
import { printThermalDocument } from "@/features/reception/api/thermalApi";
import type { Role } from "@/features/auth/schemas/authSchema";
import {
  ContextMenu,
  ContextMenuContent,
  ContextMenuItem,
  ContextMenuLabel,
  ContextMenuSeparator,
  ContextMenuTrigger,
} from "@/shared/components/ui/context-menu";
import type { VisitToken } from "../schemas/queueSchema";
import type { QueueMutationAction } from "../hooks/useQueueActions";

interface QueueTokenMenuProps {
  token: VisitToken;
  role: Role | undefined;
  busy: boolean;
  onAction: (action: QueueMutationAction, token: VisitToken) => void;
  children: ReactNode;
}

export function QueueTokenMenu({
  token,
  role,
  busy,
  onAction,
  children,
}: QueueTokenMenuProps) {
  const navigate = useNavigate();
  const desk = canAccess(role, DESK_ROLES);
  const consult = canAccess(role, CONSULT_ROLES);

  async function printSlip() {
    try {
      await printThermalDocument(token.visitId, "token");
      toast.success(`${token.tokenLabel} slip sent to the printer`);
    } catch (error) {
      toast.error(error instanceof Error ? error.message : "Could not open the slip");
    }
  }

  return (
    <ContextMenu>
      <ContextMenuTrigger asChild>{children}</ContextMenuTrigger>
      <ContextMenuContent>
        <ContextMenuLabel>
          {token.tokenLabel} · {token.patientName}
        </ContextMenuLabel>
        <ContextMenuSeparator />
        <ContextMenuItem onSelect={() => navigate(`/visits/${token.visitId}`)}>
          <ExternalLink /> Open visit
        </ContextMenuItem>
        {desk && (
          <ContextMenuItem onSelect={() => void printSlip()}>
            <Printer /> Print token slip
          </ContextMenuItem>
        )}
        {(desk || consult) && <ContextMenuSeparator />}
        {consult && token.status === "in_consult" && (
          <>
            <ContextMenuItem disabled={busy} onSelect={() => onAction("recall", token)}>
              <PhoneCall /> Recall patient
            </ContextMenuItem>
            <ContextMenuItem disabled={busy} onSelect={() => onAction("done", token)}>
              <Check /> Mark done
            </ContextMenuItem>
          </>
        )}
        {desk && token.status === "waiting" && (
          <>
            <ContextMenuItem disabled={busy} onSelect={() => onAction("skip", token)}>
              <SkipForward /> Skip token
            </ContextMenuItem>
            <ContextMenuItem
              variant="destructive"
              disabled={busy}
              onSelect={() => onAction("cancel", token)}
            >
              <Ban /> Cancel visit
            </ContextMenuItem>
          </>
        )}
        {desk && token.status === "skipped" && (
          <ContextMenuItem disabled={busy} onSelect={() => onAction("unskip", token)}>
            <RotateCcw /> Return to waiting
          </ContextMenuItem>
        )}
      </ContextMenuContent>
    </ContextMenu>
  );
}

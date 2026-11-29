import { useState } from "react";
import { format } from "date-fns";
import { LogOut } from "lucide-react";

import { DutyStatusButton } from "@/features/attendance/components/DutyStatusButton";
import { usePermissions } from "@/features/auth/hooks/usePermissions";
import { canAccess, DESK_ROLES } from "@/features/auth/lib/roles";
import { useAuth } from "@/features/auth/providers/AuthProvider";
import { AlertDialog, AlertDialogTrigger } from "@/shared/components/ui/alert-dialog";
import { Badge } from "@/shared/components/ui/badge";
import { Button } from "@/shared/components/ui/button";
import type { ShiftContext } from "../schemas/shiftSchema";
import { CloseShiftDialog } from "./CloseShiftDialog";
import { DeleteShiftButton } from "./DeleteShiftButton";

export function ShiftBar({ shift }: { shift: ShiftContext }) {
  const [open, setOpen] = useState(false);
  const { canDelete } = usePermissions();
  const { user } = useAuth();
  // Admin closes directly; reception closes with a code (see CloseShiftDialog).
  const canClose = canAccess(user?.role, DESK_ROLES);

  return (
    <div className="mb-6 flex flex-wrap items-center gap-x-6 gap-y-2 rounded-lg border bg-card px-4 py-3 text-sm">
      <div className="flex items-center gap-2">
        <Badge variant="default" className="capitalize">{shift.shiftType}</Badge>
        <span className="font-medium">{shift.businessDate}</span>
      </div>
      <span className="text-muted-foreground">
        Opened {format(new Date(shift.openedAt), "h:mm a")}
      </span>
      <div className="ml-auto flex items-center gap-2">
        {/* Phones show this in the top bar instead. */}
        <DutyStatusButton className="hidden md:inline-flex" />
        {canDelete && <DeleteShiftButton shiftId={shift.id} />}
        {canClose && (
          <AlertDialog open={open} onOpenChange={setOpen}>
            <AlertDialogTrigger asChild>
              <Button variant="outline" size="sm">
                <LogOut /> Close shift
              </Button>
            </AlertDialogTrigger>
            {open && <CloseShiftDialog key={shift.id} shift={shift} onDone={() => setOpen(false)} />}
          </AlertDialog>
        )}
      </div>
    </div>
  );
}

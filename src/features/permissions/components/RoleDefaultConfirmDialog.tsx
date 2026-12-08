import { useState } from "react";

import {
  AlertDialog, AlertDialogAction, AlertDialogCancel, AlertDialogContent, AlertDialogDescription,
  AlertDialogFooter, AlertDialogHeader, AlertDialogTitle,
} from "@/shared/components/ui/alert-dialog";
import { roleLabel } from "../lib/permissionLabels";

export interface PendingRoleChange {
  role: string;
  permissionName: string;
  displayName: string;
  revoke: boolean;
}

/** Role defaults change access for every user of the role: confirm twice. */
export function RoleDefaultConfirmDialog({
  change,
  pending,
  onConfirm,
  onClose,
}: {
  change: PendingRoleChange | null;
  pending: boolean;
  onConfirm: (change: PendingRoleChange) => void;
  onClose: () => void;
}) {
  const [step, setStep] = useState<1 | 2>(1);
  const close = () => {
    setStep(1);
    onClose();
  };
  if (!change) return null;
  const role = roleLabel(change.role);
  const verb = change.revoke ? "Remove" : "Give";
  return (
    <AlertDialog open onOpenChange={(open) => !open && !pending && close()}>
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle>
            {step === 1 ? `This changes access for ALL ${role} users. Continue?` : "Are you sure?"}
          </AlertDialogTitle>
          <AlertDialogDescription>
            {step === 1
              ? `${verb} "${change.displayName}" ${change.revoke ? "from" : "to"} the ${role} role. Every ${role} login is affected at once.`
              : `Confirm again: ${verb.toLowerCase()} "${change.displayName}" for every ${role} user. For one person, use a user override instead.`}
          </AlertDialogDescription>
        </AlertDialogHeader>
        <AlertDialogFooter>
          <AlertDialogCancel disabled={pending}>Cancel</AlertDialogCancel>
          <AlertDialogAction
            variant={change.revoke ? "destructive" : "default"}
            disabled={pending}
            onClick={(event) => {
              event.preventDefault();
              if (step === 1) setStep(2);
              else onConfirm(change);
            }}
          >
            {step === 1 ? "Continue" : `${verb} for all ${role} users`}
          </AlertDialogAction>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  );
}

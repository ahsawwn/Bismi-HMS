import { cloneElement, isValidElement, type ReactElement, type ReactNode } from "react";

import { Tooltip, TooltipContent, TooltipTrigger } from "@/shared/components/ui/tooltip";
import { usePermission } from "../hooks/usePermission";

/**
 * Shows the action disabled with a tooltip when the user lacks the permission
 * (never hidden: staff and admins can see why). `fallback` replaces it instead.
 * The server still checks role AND permission on every wired command.
 */
export function RequirePermission({
  permission,
  action,
  fallback,
  children,
}: {
  permission: string;
  /** Finishes "You don't have permission to …"; defaults to the permission name. */
  action?: string;
  fallback?: ReactNode;
  children: ReactElement<{ disabled?: boolean }>;
}) {
  const { allowed, loading } = usePermission(permission);
  if (allowed) return children;
  if (fallback !== undefined && !loading) return <>{fallback}</>;
  const disabled = isValidElement(children) ? cloneElement(children, { disabled: true }) : children;
  if (loading) return disabled;
  return (
    <Tooltip>
      <TooltipTrigger asChild>
        <span tabIndex={0} className="inline-flex cursor-not-allowed" aria-disabled="true">
          {disabled}
        </span>
      </TooltipTrigger>
      <TooltipContent>{deniedMessage(action ?? permission.replace(/_/g, " "))}</TooltipContent>
    </Tooltip>
  );
}

export function deniedMessage(action: string): string {
  return `You don't have permission to ${action}`;
}

import { Fragment, type ReactNode } from "react";

import {
  ContextMenu,
  ContextMenuContent,
  ContextMenuItem,
  ContextMenuLabel,
  ContextMenuSeparator,
  ContextMenuTrigger,
} from "@/shared/components/ui/context-menu";

export interface RowContextAction {
  label: string;
  onSelect: () => void;
  icon?: ReactNode;
  destructive?: boolean;
  disabled?: boolean;
  separatorBefore?: boolean;
}

/** Right-click actions shared by table rows across feature pages. */
export function RowContextMenu({
  actions,
  label = "Row actions",
  children,
}: {
  actions: RowContextAction[];
  label?: string;
  children: ReactNode;
}) {
  if (actions.length === 0) return <>{children}</>;

  return (
    <ContextMenu>
      <ContextMenuTrigger asChild>{children}</ContextMenuTrigger>
      <ContextMenuContent>
        <ContextMenuLabel>{label}</ContextMenuLabel>
        {actions.map((action) => (
          <Fragment key={action.label}>
            {action.separatorBefore && <ContextMenuSeparator />}
            <ContextMenuItem
              onSelect={action.onSelect}
              disabled={action.disabled}
              variant={action.destructive ? "destructive" : "default"}
            >
              {action.icon}
              {action.label}
            </ContextMenuItem>
          </Fragment>
        ))}
      </ContextMenuContent>
    </ContextMenu>
  );
}

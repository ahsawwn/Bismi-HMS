import { Link } from "react-router-dom";
import { Server } from "lucide-react";

import { Button } from "@/shared/components/ui/button";
import { requiresServerUrl } from "@/shared/lib/platform";
import { cn } from "@/shared/lib/utils";

/** Android only: a way back to the connect screen when the server is wrong or down. */
export function ChangeServerLink({
  className,
  compact = false,
}: {
  className?: string;
  /** Icon-only below `sm` (the offline strip needs the room for its message). */
  compact?: boolean;
}) {
  if (!requiresServerUrl()) return null;
  return (
    <Button asChild variant="ghost" size="sm" className={cn("h-11", className)}>
      <Link to="/connect" aria-label="Change server">
        <Server aria-hidden="true" />
        <span className={compact ? "max-sm:sr-only" : undefined}>Change server</span>
      </Link>
    </Button>
  );
}

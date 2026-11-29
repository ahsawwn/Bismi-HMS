import { Link } from "react-router-dom";
import { Server } from "lucide-react";

import { Button } from "@/shared/components/ui/button";
import { requiresServerUrl } from "@/shared/lib/platform";
import { cn } from "@/shared/lib/utils";

/** Android only: a way back to the connect screen when the server is wrong or down. */
export function ChangeServerLink({ className }: { className?: string }) {
  if (!requiresServerUrl()) return null;
  return (
    <Button asChild variant="ghost" size="sm" className={cn("h-11", className)}>
      <Link to="/connect">
        <Server aria-hidden="true" /> Change server
      </Link>
    </Button>
  );
}

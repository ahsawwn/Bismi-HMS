import type { ReactNode } from "react";

import { cn } from "@/shared/lib/utils";

interface SectionHeaderProps {
  title: string;
  actions?: ReactNode;
  className?: string;
}

/** Small uppercase heading used to label groups of content inside a page. */
export function SectionHeader({ title, actions, className }: SectionHeaderProps) {
  return (
    <div className={cn("flex items-center justify-between gap-3", className)}>
      <h2 className="text-sm font-medium tracking-wider text-muted-foreground uppercase">
        {title}
      </h2>
      {actions}
    </div>
  );
}

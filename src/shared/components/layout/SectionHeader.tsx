import type { ReactNode } from "react";

import { cn } from "@/shared/lib/utils";

interface SectionHeaderProps {
  title: string;
  actions?: ReactNode;
  className?: string;
}

/** 18px heading used to label groups of content inside a page. */
export function SectionHeader({ title, actions, className }: SectionHeaderProps) {
  return (
    <div className={cn("flex items-center justify-between gap-3", className)}>
      <h2 className="text-lg font-semibold">
        {title}
      </h2>
      {actions}
    </div>
  );
}

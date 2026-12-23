import type { ReactNode } from "react";

import { cn } from "@/shared/lib/utils";

export type PageWidth = "narrow" | "default" | "wide" | "full";

const WIDTHS: Record<PageWidth, string> = {
  narrow: "max-w-[720px]",
  default: "max-w-[1100px]",
  wide: "max-w-[1440px]",
  full: "max-w-none",
};

interface PageContainerProps {
  /**
   * Settings / forms = narrow, lists and detail pages = wide, dashboards = full.
   * Page padding (p-6 at lg, p-8 at 2xl) comes from MainLayout so the shift bar lines up.
   */
  max?: PageWidth;
  className?: string;
  children: ReactNode;
}

/** The only place a page's max width is set — never put max-w-* on a page root. */
export function PageContainer({ max = "wide", className, children }: PageContainerProps) {
  return <div className={cn("mx-auto w-full space-y-6", WIDTHS[max], className, "short:space-y-4")}>{children}</div>;
}

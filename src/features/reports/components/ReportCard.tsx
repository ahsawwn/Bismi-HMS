import type { ReactNode } from "react";
import { FileDown, type LucideIcon } from "lucide-react";

import { Button } from "@/shared/components/ui/button";
import {
  Dialog, DialogBody, DialogContent, DialogDescription, DialogHeader, DialogTitle, DialogTrigger,
} from "@/shared/components/ui/dialog";

export interface ReportDefinition {
  icon: LucideIcon;
  title: string;
  description: string;
  /** Needs more room than a plain form, e.g. a results table under it. */
  wide?: boolean;
}

/** One report: what it covers, and Generate, which asks for the period or record. */
export function ReportCard({ report, children }: { report: ReportDefinition; children: ReactNode }) {
  const { icon: Icon, title, description, wide } = report;
  return (
    <Dialog>
      <li className="flex flex-col gap-4 rounded-xl border border-border/60 bg-card p-6 shadow-card">
        <span className="flex size-11 items-center justify-center rounded-md bg-primary/10 text-primary">
          <Icon className="size-5" aria-hidden="true" />
        </span>
        <div className="space-y-1">
          <h2 className="text-lg leading-tight font-semibold">{title}</h2>
          <p className="text-[13px] leading-relaxed text-muted-foreground">{description}</p>
        </div>
        <DialogTrigger asChild>
          <Button variant="outline" className="mt-auto w-fit" aria-label={`Generate ${title} report`}>
            <FileDown /> Generate
          </Button>
        </DialogTrigger>
      </li>
      <DialogContent size={wide ? "complex" : "form"}>
        <DialogHeader>
          <DialogTitle>{title}</DialogTitle>
          <DialogDescription>{description}</DialogDescription>
        </DialogHeader>
        <DialogBody>{children}</DialogBody>
      </DialogContent>
    </Dialog>
  );
}

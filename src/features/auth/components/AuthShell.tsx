import type { ReactNode } from "react";
import { Hospital } from "lucide-react";

import { InstallAppButton } from "@/shared/components/pwa/InstallAppButton";

interface AuthShellProps {
  title: string;
  description: string;
  children: ReactNode;
  /** Wider content column, for tables (setup credentials). */
  wide?: boolean;
}

const HOSPITAL_NAME = "Bismi Complex Hospital";
const TAGLINE = "Patients, clinics, lab, pharmacy and accounts — one desk.";

/** Two-panel auth layout: brand panel on the left (lg:), brand strip on phones. */
export function AuthShell({ title, description, children, wide = false }: AuthShellProps) {
  return (
    <div className="flex min-h-dvh flex-col bg-background lg:flex-row">
      <aside className="hidden flex-col justify-between bg-primary p-10 text-primary-foreground lg:flex lg:w-[45%]">
        <div className="flex size-12 items-center justify-center rounded-lg bg-primary-foreground/10">
          <Hospital className="size-6" aria-hidden="true" />
        </div>
        <div className="space-y-3">
          <p className="text-3xl font-semibold">{HOSPITAL_NAME}</p>
          <p className="max-w-sm text-primary-foreground/70">{TAGLINE}</p>
        </div>
        <p className="text-xs text-primary-foreground/70">Hospital management · LAN edition</p>
      </aside>

      <div className="flex items-center gap-3 bg-primary px-4 py-3 text-primary-foreground lg:hidden">
        <Hospital className="size-5 shrink-0" aria-hidden="true" />
        <p className="truncate text-sm font-semibold">{HOSPITAL_NAME}</p>
      </div>

      <main className="flex flex-1 items-center justify-center p-6 md:p-10">
        <div className={wide ? "w-full max-w-2xl space-y-6" : "w-full max-w-sm space-y-6"}>
          <div className="space-y-1">
            <h1 className="text-2xl font-semibold">{title}</h1>
            <p className="text-sm text-muted-foreground">{description}</p>
          </div>
          {children}
          <InstallAppButton className="w-full" />
        </div>
      </main>
    </div>
  );
}

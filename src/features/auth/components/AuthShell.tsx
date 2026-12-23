import type { ReactNode } from "react";
import { HeartPulse } from "lucide-react";

import { LiveClock } from "@/shared/components/layout/LiveClock";
import { InstallAppButton } from "@/shared/components/pwa/InstallAppButton";
import { HOSPITAL_NAME } from "@/shared/lib/brand";
import { cn } from "@/shared/lib/utils";
import { BrandArt } from "./BrandArt";

interface AuthShellProps {
  title: string;
  description: string;
  children: ReactNode;
  /** Wider content column, for tables (setup credentials). */
  wide?: boolean;
}

function BrandMark() {
  return (
    <span className="flex size-12 shrink-0 items-center justify-center rounded-lg bg-brand-foreground text-brand">
      <HeartPulse className="size-6.5" aria-hidden="true" />
    </span>
  );
}

/** Sign-in frame. lg: one floating card, brand panel beside the form. Below: brand header, form as a sheet over it. */
export function AuthShell({ title, description, children, wide = false }: AuthShellProps) {
  return (
    <div className="flex min-h-dvh flex-col bg-brand lg:items-center lg:justify-center lg:bg-background lg:p-6">
      <div
        className={cn(
          "flex w-full flex-1 flex-col lg:min-h-[min(40rem,calc(100dvh-3rem))] lg:flex-none lg:flex-row lg:overflow-hidden lg:rounded-2xl lg:border lg:bg-card lg:shadow-elevated",
          wide ? "lg:max-w-6xl" : "lg:max-w-5xl",
        )}
      >
        <aside
          className={cn(
            "relative flex shrink-0 flex-col justify-between overflow-hidden bg-brand text-brand-foreground lg:p-10",
            wide ? "lg:w-1/3" : "lg:w-[46%]",
          )}
        >
          <BrandArt />
          <div className="relative flex items-center gap-4 px-6 pt-[max(2rem,env(safe-area-inset-top))] pb-8 lg:p-0">
            <BrandMark />
            <div className="min-w-0 lg:hidden">
              <p className="text-xl leading-tight font-semibold tracking-tight">{HOSPITAL_NAME}</p>
              <p className="text-sm opacity-75">Hospital management</p>
            </div>
          </div>
          <div className="relative hidden space-y-10 lg:block">
            <div className="space-y-3">
              <p className="text-4xl leading-[1.1] font-semibold tracking-tight text-balance">{HOSPITAL_NAME}</p>
              <p className="max-w-xs text-[15px] leading-relaxed opacity-75">
                Patients, clinics, lab, pharmacy and accounts in one place.
              </p>
            </div>
            <LiveClock className="border-t border-brand-foreground/15 pt-6 text-[34px]" />
          </div>
        </aside>

        <main className="flex flex-1 justify-center rounded-t-2xl bg-card px-6 py-8 md:items-center md:p-10 lg:rounded-none">
          <div className={cn("w-full animate-slide-up space-y-7", wide ? "max-w-2xl" : "max-w-sm")}>
            <div className="space-y-1.5">
              <h1 className="text-[28px] leading-9 font-semibold">{title}</h1>
              <p className="text-[15px] text-muted-foreground">{description}</p>
            </div>
            {children}
            <InstallAppButton className="w-full" />
          </div>
        </main>
      </div>
    </div>
  );
}

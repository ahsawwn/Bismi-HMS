import type { ReactNode } from "react";

import { PageHeader } from "@/shared/components/layout/PageHeader";

export function SettingsTabShell({
  title,
  description,
  action,
  children,
}: {
  title: string;
  description: string;
  action?: ReactNode;
  children: ReactNode;
}) {
  return (
    <div className="space-y-6">
      <div className="flex flex-wrap items-start justify-between gap-3">
        <PageHeader title={title} description={description} />
        {action}
      </div>
      {children}
    </div>
  );
}

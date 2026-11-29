import { TestTubes } from "lucide-react";

import { EmptyState } from "@/shared/components/layout/EmptyState";

/** Placeholder until send-out labs ship (the sidebar item is marked coming soon too). */
export function ExternalLabsSettingsTab() {
  return (
    <EmptyState
      icon={TestTubes}
      title="External labs are coming soon"
      description="Partner laboratories, send-out tests and their turnaround times will be configured here."
    />
  );
}

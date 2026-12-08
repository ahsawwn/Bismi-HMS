import { RotateCcw, Save } from "lucide-react";

import { Button } from "@/shared/components/ui/button";
import { useReportSettingsDirty } from "./SettingsDirtyGuard";
import { RequirePermission } from "@/features/permissions/components/RequirePermission";

export function StickySaveBar({
  dirty,
  saving,
  onSave,
  onReset,
}: {
  dirty: boolean;
  saving: boolean;
  onSave: () => void;
  onReset: () => void;
}) {
  useReportSettingsDirty(dirty);
  if (!dirty && !saving) return null;
  return (
    <div
      role="region"
      aria-label="Unsaved changes"
      className="sticky bottom-4 z-20 mt-4 flex items-center gap-2 rounded-lg border bg-background/95 py-2 pr-2 pl-4 shadow-lg backdrop-blur"
    >
      <span className="size-2 shrink-0 rounded-full bg-primary" aria-hidden="true" />
      <p className="flex-1 text-sm font-medium">Unsaved changes</p>
      <Button type="button" variant="ghost" onClick={onReset} disabled={saving}>
        <RotateCcw /> Reset
      </Button>
      <RequirePermission permission="manage_settings" action="change settings">
        <Button type="button" onClick={onSave} loading={saving}>
          <Save /> {saving ? "Saving…" : "Save"}
        </Button>
      </RequirePermission>
    </div>
  );
}

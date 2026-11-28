import { RotateCcw, Save } from "lucide-react";

import { Button } from "@/shared/components/ui/button";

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
  if (!dirty && !saving) return null;
  return (
    <div className="sticky bottom-0 z-20 -mx-1 mt-4 flex items-center justify-end gap-2 rounded-lg border bg-background/95 px-3 py-2 shadow-lg backdrop-blur">
      <Button type="button" variant="ghost" onClick={onReset} disabled={saving}>
        <RotateCcw /> Reset
      </Button>
      <Button type="button" onClick={onSave} loading={saving}>
        <Save /> {saving ? "Saving…" : "Save changes"}
      </Button>
    </div>
  );
}

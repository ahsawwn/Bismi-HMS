import { useState } from "react";
import { Ban, Building2, CircleCheck, FlaskConical, FolderInput, Percent, Tag } from "lucide-react";

import { Button } from "@/shared/components/ui/button";
import { BulkActionDialog, type BulkAction } from "./BulkActionDialog";

/** Sticky bar shown while tests are selected. Price actions are admin-only. */
export function BulkBar({
  selectedIds,
  isAdmin,
  onClear,
}: {
  selectedIds: number[];
  isAdmin: boolean;
  onClear: () => void;
}) {
  const [action, setAction] = useState<BulkAction | null>(null);
  if (selectedIds.length === 0) return null;
  const item = (value: BulkAction, label: string, Icon: typeof Tag) => (
    <Button size="sm" variant="outline" onClick={() => setAction(value)}>
      <Icon /> {label}
    </Button>
  );
  return (
    <div className="sticky bottom-3 z-10 flex flex-wrap items-center gap-2 rounded-lg border bg-card p-2 shadow-lg">
      <span className="tabular px-2 text-sm font-medium">{selectedIds.length} selected</span>
      {isAdmin && item("set_price", "Set price", Tag)}
      {isAdmin && item("adjust_price", "Change by %", Percent)}
      {item("set_category", "Move to category", FolderInput)}
      {item("mark_in_house", "Mark in-house", FlaskConical)}
      {item("mark_external", "Mark external (IDC)", Building2)}
      {item("deactivate", "Deactivate", Ban)}
      {item("activate", "Activate", CircleCheck)}
      <Button size="sm" variant="ghost" className="ml-auto" onClick={onClear}>Clear</Button>
      {action && (
        <BulkActionDialog
          action={action}
          testIds={selectedIds}
          onClose={() => setAction(null)}
          onDone={() => {
            setAction(null);
            onClear();
          }}
        />
      )}
    </div>
  );
}

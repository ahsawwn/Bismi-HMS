import { useState } from "react";

import { Checkbox } from "@/shared/components/ui/checkbox";
import { Input } from "@/shared/components/ui/input";
import type { ChatUser } from "../schemas/chatSchema";

interface MemberPickerProps {
  users: ChatUser[];
  value: number[];
  onChange: (ids: number[]) => void;
  /** Always in the group (the creator); shown ticked and locked. */
  lockedId?: number;
}

/** Searchable multi-select of staff logins. */
export function MemberPicker({ users, value, onChange, lockedId }: MemberPickerProps) {
  const [query, setQuery] = useState("");
  const needle = query.trim().toLowerCase();
  const shown = users.filter(
    (user) => !needle || user.fullName.toLowerCase().includes(needle) || user.roleLabel.toLowerCase().includes(needle),
  );
  const toggle = (id: number, on: boolean) => onChange(on ? [...value, id] : value.filter((existing) => existing !== id));

  return (
    <div className="grid gap-2">
      <Input placeholder="Search staff" value={query} onChange={(event) => setQuery(event.target.value)} />
      <div className="max-h-56 overflow-y-auto rounded-md border">
        {shown.map((user) => {
          const locked = user.id === lockedId;
          const checked = locked || value.includes(user.id);
          return (
            <label key={user.id} className="flex cursor-pointer items-center gap-3 border-b px-3 py-2 text-sm last:border-b-0 hover:bg-accent/50">
              <Checkbox checked={checked} disabled={locked} onCheckedChange={(next) => toggle(user.id, next === true)} />
              <span className="flex-1">{user.fullName}{locked && " (you)"}</span>
              <span className="text-xs text-muted-foreground">{user.roleLabel}</span>
            </label>
          );
        })}
        {shown.length === 0 && <p className="p-3 text-sm text-muted-foreground">No staff match.</p>}
      </div>
      <p className="text-xs text-muted-foreground">{value.filter((id) => id !== lockedId).length} selected</p>
    </div>
  );
}

import { MessagesSquare } from "lucide-react";
import { useState } from "react";
import { useSearchParams } from "react-router-dom";

import { EmptyState } from "@/shared/components/layout/EmptyState";
import { PageContainer } from "@/shared/components/layout/PageContainer";
import { ChatThread } from "./components/ChatThread";
import { GroupRail } from "./components/GroupRail";
import { MembersDialog } from "./components/MembersDialog";
import { NewGroupDialog } from "./components/NewGroupDialog";
import { useChatGroups } from "./hooks/useChat";

/** `/chat?group=` (every role): my groups on the left, the open thread on the right. */
export default function ChatPage() {
  const groups = useChatGroups();
  const [params, setParams] = useSearchParams();
  const [creating, setCreating] = useState(false);
  const [viewingMembers, setViewingMembers] = useState(false);
  const requested = Number(params.get("group"));
  const selected = groups.data?.find((group) => group.id === requested) ?? groups.data?.[0] ?? null;
  const select = (id: number) => setParams({ group: String(id) }, { replace: true });

  return (
    <PageContainer max="full">
      <div className="grid h-[calc(100dvh-7.5rem)] md:h-[calc(100dvh-15.5rem)] min-h-[420px] grid-cols-[minmax(240px,320px)_1fr] overflow-hidden rounded-xl border border-border/60 bg-card shadow-card">
        <GroupRail
          groups={groups.data}
          loading={groups.isPending}
          selectedId={selected?.id ?? null}
          onSelect={select}
          onNewGroup={() => setCreating(true)}
        />
        {selected ? (
          <ChatThread key={selected.id} group={selected} onViewMembers={() => setViewingMembers(true)} />
        ) : (
          <div className="flex items-center justify-center">
            <EmptyState
              icon={MessagesSquare}
              title={groups.isPending ? "Loading groups…" : "No groups yet"}
              description="Your role group appears here; you can also start a group of your own."
            />
          </div>
        )}
      </div>
      {creating && <NewGroupDialog onClose={() => setCreating(false)} onCreated={(group) => select(group.id)} />}
      {viewingMembers && selected && <MembersDialog group={selected} onClose={() => setViewingMembers(false)} />}
    </PageContainer>
  );
}

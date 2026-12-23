import { MessagesSquare } from "lucide-react";
import { useState } from "react";
import { useSearchParams } from "react-router-dom";

import { EmptyState } from "@/shared/components/layout/EmptyState";
import { useIsPhone } from "@/shared/hooks/useIsPhone";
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
  // Phones show one pane at a time; the thread must not mount (and mark itself read) behind the list.
  const phone = useIsPhone();
  const threadOpen = params.has("group") && selected !== null;
  const select = (id: number) => setParams({ group: String(id) }, { replace: true });

  return (
    <PageContainer max="full">
      <div className="grid h-[calc(100dvh-13rem)] min-h-[420px] md:h-[calc(100dvh-15.5rem)] md:grid-cols-[minmax(240px,320px)_1fr] short:h-[calc(100dvh-12.5rem)] overflow-hidden rounded-xl border border-border/60 bg-card shadow-card">
        {!(phone && threadOpen) && (
          <GroupRail
            groups={groups.data}
            loading={groups.isPending}
            selectedId={phone ? null : (selected?.id ?? null)}
            onSelect={select}
            onNewGroup={() => setCreating(true)}
          />
        )}
        {phone && !threadOpen ? null : selected ? (
          <ChatThread
            key={selected.id}
            group={selected}
            onViewMembers={() => setViewingMembers(true)}
            onBack={phone ? () => setParams({}, { replace: true }) : undefined}
          />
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

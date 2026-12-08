import { MessagesSquare, Users } from "lucide-react";
import { useEffect, useMemo, useState } from "react";

import { useAuth } from "@/features/auth/providers/AuthProvider";
import { EmptyState } from "@/shared/components/layout/EmptyState";
import { Button } from "@/shared/components/ui/button";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { useChatThread, useDeleteMessage, useEditMessage, useMarkRead, useSendMessage } from "../hooks/useChat";
import { useThreadScroll } from "../hooks/useThreadScroll";
import { threadRows } from "../lib/chatTime";
import type { ChatGroup, ChatMessage } from "../schemas/chatSchema";
import { Composer } from "./Composer";
import { DeleteMessageDialog } from "./DeleteMessageDialog";
import { MessageRow } from "./MessageRow";

/** Right panel: header, the thread (older pages load on scroll up), composer. */
export function ChatThread({ group, onViewMembers }: { group: ChatGroup; onViewMembers: () => void }) {
  const { user } = useAuth();
  const thread = useChatThread(group.id);
  const send = useSendMessage();
  const edit = useEditMessage();
  const remove = useDeleteMessage();
  const markRead = useMarkRead();
  const [replyTo, setReplyTo] = useState<ChatMessage | null>(null);
  const [editing, setEditing] = useState<ChatMessage | null>(null);
  const [deleting, setDeleting] = useState<ChatMessage | null>(null);

  const messages = useMemo(() => [...(thread.data?.pages ?? [])].reverse().flatMap((page) => page.messages), [thread.data]);
  const rows = useMemo(() => threadRows(messages), [messages]);
  const last = messages.length > 0 ? messages[messages.length - 1] : null;
  const scroll = useThreadScroll({
    lastId: last?.id ?? null,
    count: messages.length,
    hasOlder: thread.hasNextPage,
    loadingOlder: thread.isFetchingNextPage,
    loadOlder: thread.fetchNextPage,
    ownLastId: last?.senderId === user?.id,
  });

  // Opening the group (or a new message while it is open) clears its badge.
  const lastId = last?.id;
  const { mutate: mark } = markRead;
  useEffect(() => {
    if (lastId !== undefined && group.unreadCount > 0) mark({ groupId: group.id, messageId: lastId });
  }, [group.id, group.unreadCount, lastId, mark]);

  useEffect(() => {
    setReplyTo(null);
    setEditing(null);
  }, [group.id]);

  const submit = async (body: string) => {
    try {
      if (editing) await edit.mutateAsync({ id: editing.id, body });
      else await send.mutateAsync({ groupId: group.id, body, replyToId: replyTo?.id ?? null });
      setEditing(null);
      setReplyTo(null);
      return true;
    } catch {
      return false; // the mutation's onError toast explains it
    }
  };

  return (
    <section className="flex min-h-0 min-w-0 flex-col">
      <header className="flex items-center justify-between gap-3 border-b px-4 py-3">
        <div className="min-w-0">
          <h2 className="truncate font-semibold">{group.name}</h2>
          <p className="text-xs text-muted-foreground">{group.memberCount} members</p>
        </div>
        <Button size="sm" variant="outline" onClick={onViewMembers}>
          <Users /> View members
        </Button>
      </header>
      <div ref={scroll.ref} onScroll={scroll.onScroll} className="min-h-0 flex-1 overflow-y-auto px-2 pb-3">
        {thread.isFetchingNextPage && <p className="py-2 text-center text-xs text-muted-foreground">Loading older messages…</p>}
        {thread.isPending && (
          <div className="space-y-4 p-3">
            {Array.from({ length: 4 }, (_, index) => <Skeleton key={index} className="h-10 w-2/3" />)}
          </div>
        )}
        {thread.isSuccess && messages.length === 0 && (
          <EmptyState icon={MessagesSquare} title="No messages yet" description={`Say hello to ${group.name}.`} />
        )}
        {rows.map((row) => (
          <div key={row.message.id}>
            {row.day && (
              <div className="my-4 flex items-center gap-3 text-xs text-muted-foreground">
                <span className="h-px flex-1 bg-border" />
                {row.day}
                <span className="h-px flex-1 bg-border" />
              </div>
            )}
            <MessageRow
              row={row}
              userId={user?.id}
              highlighted={scroll.highlight === row.message.id}
              onReply={(message) => { setEditing(null); setReplyTo(message); }}
              onEdit={(message) => { setReplyTo(null); setEditing(message); }}
              onDelete={setDeleting}
              onJump={(id) => void scroll.jumpTo(id)}
            />
          </div>
        ))}
      </div>
      <Composer
        replyTo={replyTo}
        editing={editing}
        pending={send.isPending || edit.isPending}
        onCancel={() => { setReplyTo(null); setEditing(null); }}
        onSubmit={submit}
      />
      {deleting && (
        <DeleteMessageDialog
          pending={remove.isPending}
          onCancel={() => setDeleting(null)}
          onConfirm={() => remove.mutate(deleting.id, { onSettled: () => setDeleting(null) })}
        />
      )}
    </section>
  );
}

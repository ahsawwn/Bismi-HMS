import { ChevronLeft, MessagesSquare, Users } from "lucide-react";
import { useEffect, useMemo, useState } from "react";

import { useAuth } from "@/features/auth/providers/AuthProvider";
import { EmptyState } from "@/shared/components/layout/EmptyState";
import { Button } from "@/shared/components/ui/button";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { cn } from "@/shared/lib/utils";
import { useChatThread, useDeleteMessage, useEditMessage, useMarkRead, useSendMessage } from "../hooks/useChat";
import { useThreadScroll } from "../hooks/useThreadScroll";
import { threadRows } from "../lib/chatTime";
import type { ChatGroup, ChatMessage } from "../schemas/chatSchema";
import { Composer } from "./Composer";
import { DeleteMessageDialog } from "./DeleteMessageDialog";
import { MessageRow } from "./MessageRow";

/** Right panel: header, the thread (older pages load on scroll up), composer. */
export function ChatThread({ group, onViewMembers, onBack }: {
  group: ChatGroup;
  onViewMembers: () => void;
  /** Phones only: return to the group list. */
  onBack?: () => void;
}) {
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
        {onBack && (
          <Button size="icon" variant="ghost" aria-label="Back to groups" onClick={onBack} className="-ml-2">
            <ChevronLeft />
          </Button>
        )}
        <div className="min-w-0 flex-1">
          <h2 className="truncate text-lg leading-tight font-semibold">{group.name}</h2>
          <p className="text-xs text-muted-foreground">{group.memberCount} members</p>
        </div>
        <Button size="sm" variant="outline" onClick={onViewMembers}>
          <Users /> View members
        </Button>
      </header>
      <div ref={scroll.ref} onScroll={scroll.onScroll} className="min-h-0 flex-1 overflow-y-auto px-4 pb-4">
        {thread.isFetchingNextPage && <p className="py-2 text-center text-xs text-muted-foreground">Loading older messages…</p>}
        {thread.isPending && (
          <div className="space-y-4 p-3">
            {Array.from({ length: 4 }, (_, index) => (
              <Skeleton key={index} className={cn("h-10 w-1/2 rounded-xl", index % 2 === 1 && "ml-auto")} />
            ))}
          </div>
        )}
        {thread.isSuccess && messages.length === 0 && (
          <EmptyState icon={MessagesSquare} title="No messages yet" description={`Say hello to ${group.name}.`} />
        )}
        {rows.map((row) => (
          <div key={row.message.id}>
            {row.day && (
              <p className="my-4 text-center text-xs font-medium text-muted-foreground">{row.day}</p>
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

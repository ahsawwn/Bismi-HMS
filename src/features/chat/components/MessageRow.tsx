import { Copy, CornerUpLeft, MoreHorizontal, Pencil, Trash2 } from "lucide-react";
import { toast } from "sonner";

import { Button } from "@/shared/components/ui/button";
import {
  DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger,
} from "@/shared/components/ui/dropdown-menu";
import { copyText } from "@/shared/lib/clipboard";
import { cn } from "@/shared/lib/utils";
import { canDelete, canEdit, timeLabel, type ThreadRow } from "../lib/chatTime";
import type { ChatMessage } from "../schemas/chatSchema";

interface MessageRowProps {
  row: ThreadRow;
  userId: number | undefined;
  highlighted: boolean;
  onReply: (message: ChatMessage) => void;
  onEdit: (message: ChatMessage) => void;
  onDelete: (message: ChatMessage) => void;
  onJump: (messageId: number) => void;
}

/** One bubble: own messages right, others left; name + time on the first of a sender run. */
export function MessageRow({ row, userId, highlighted, onReply, onEdit, onDelete, onJump }: MessageRowProps) {
  const { message, showHeader } = row;
  const own = message.senderId === userId;
  const deleted = message.deletedAt !== null;
  const copy = () =>
    copyText(message.body).then(
      (copied) => (copied ? toast.success("Copied") : toast.error("Could not copy the message")),
      (error: unknown) => toast.error(error instanceof Error ? error.message : "Could not copy"),
    );

  return (
    <div
      id={`chat-msg-${message.id}`}
      className={cn("group flex flex-col", own ? "items-end" : "items-start", showHeader ? "mt-4" : "mt-1")}
    >
      {showHeader && (
        <p className="mb-1 px-3 text-xs text-muted-foreground">
          {!own && <span className="font-medium text-foreground">{message.senderName} · </span>}
          <span className="tabular">{timeLabel(message.createdAt)}</span>
        </p>
      )}
      <div className={cn("flex max-w-[75%] items-center gap-1", own && "flex-row-reverse")}>
        <div
          className={cn(
            "min-w-0 rounded-xl px-3.5 py-2 text-sm transition-shadow",
            own ? "rounded-br-sm bg-primary text-primary-foreground" : "rounded-bl-sm bg-muted",
            deleted && "border border-dashed bg-transparent text-muted-foreground italic",
            highlighted && "ring-2 ring-ring ring-offset-2 ring-offset-card",
          )}
        >
          {message.replyToId !== null && (
            <button
              type="button"
              onClick={() => message.replyToId !== null && onJump(message.replyToId)}
              className={cn(
                "mb-1.5 block w-full rounded-md border-l-2 border-current px-2 py-1 text-left text-xs not-italic outline-none focus-visible:ring-2 focus-visible:ring-ring",
                own && !deleted ? "bg-black/15 hover:bg-black/20" : "bg-background/70 text-foreground hover:bg-background",
              )}
            >
              <span className="font-semibold">{message.replyToSenderName}</span>
              <span className="line-clamp-2">{message.replyToDeleted ? "Message deleted" : message.replyToBody}</span>
            </button>
          )}
          {deleted ? (
            "Message deleted"
          ) : (
            <p className="break-words whitespace-pre-wrap">
              {message.body}
              {message.editedAt && <span className="ml-1.5 text-xs opacity-80">(edited)</span>}
            </p>
          )}
        </div>
        {!deleted && (
          <div className="opacity-0 transition-opacity group-hover:opacity-100 focus-within:opacity-100 has-[[data-state=open]]:opacity-100 pointer-coarse:opacity-100">
            <DropdownMenu>
              <DropdownMenuTrigger asChild>
                <Button size="icon" variant="ghost" className="size-8 rounded-full" aria-label="Message actions">
                  <MoreHorizontal />
                </Button>
              </DropdownMenuTrigger>
              <DropdownMenuContent align="end">
                <DropdownMenuItem onSelect={() => onReply(message)}><CornerUpLeft /> Reply</DropdownMenuItem>
                <DropdownMenuItem onSelect={() => void copy()}><Copy /> Copy</DropdownMenuItem>
                {canEdit(message, userId) && (
                  <DropdownMenuItem onSelect={() => onEdit(message)}><Pencil /> Edit</DropdownMenuItem>
                )}
                {canDelete(message, userId) && (
                  <DropdownMenuItem variant="destructive" onSelect={() => onDelete(message)}><Trash2 /> Delete</DropdownMenuItem>
                )}
              </DropdownMenuContent>
            </DropdownMenu>
          </div>
        )}
      </div>
    </div>
  );
}

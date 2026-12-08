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

/** One message: header on the first of a sender run, quote, body, actions on hover. */
export function MessageRow({ row, userId, highlighted, onReply, onEdit, onDelete, onJump }: MessageRowProps) {
  const { message, showHeader } = row;
  const deleted = message.deletedAt !== null;
  const copy = () =>
    copyText(message.body).then(
      (copied) => (copied ? toast.success("Copied") : toast.error("Could not copy the message")),
      (error: unknown) => toast.error(error instanceof Error ? error.message : "Could not copy"),
    );

  return (
    <div
      id={`chat-msg-${message.id}`}
      className={cn(
        "group relative rounded-md px-3 transition-colors hover:bg-accent/40",
        showHeader ? "mt-3 pt-1" : "mt-0.5",
        highlighted && "bg-primary/10",
      )}
    >
      {showHeader && (
        <div className="flex items-baseline gap-2">
          <span className="text-sm font-semibold">{message.senderName}</span>
          <span className="text-xs text-muted-foreground tabular">{timeLabel(message.createdAt)}</span>
        </div>
      )}
      {message.replyToId !== null && (
        <button
          type="button"
          onClick={() => message.replyToId !== null && onJump(message.replyToId)}
          className="my-1 block max-w-xl border-l-2 border-primary/60 bg-muted/60 px-2 py-1 text-left text-xs text-muted-foreground hover:bg-muted"
        >
          <span className="font-medium text-foreground">{message.replyToSenderName}</span>
          <span className="line-clamp-2">{message.replyToDeleted ? "Message deleted" : message.replyToBody}</span>
        </button>
      )}
      {deleted ? (
        <p className="pb-1 text-sm italic text-muted-foreground">Message deleted</p>
      ) : (
        <p className="whitespace-pre-wrap break-words pb-1 text-sm">
          {message.body}
          {message.editedAt && <span className="ml-1.5 text-xs text-muted-foreground">(edited)</span>}
        </p>
      )}
      {!deleted && (
        <div className="absolute top-0 right-2 opacity-0 transition-opacity group-hover:opacity-100 has-[[data-state=open]]:opacity-100">
          <DropdownMenu>
            <DropdownMenuTrigger asChild>
              <Button size="icon" variant="outline" className="size-7" aria-label="Message actions">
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
  );
}

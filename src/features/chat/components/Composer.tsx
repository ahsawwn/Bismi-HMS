import { SendHorizontal, X } from "lucide-react";
import { useEffect, useRef, useState } from "react";

import { Button } from "@/shared/components/ui/button";
import { Textarea } from "@/shared/components/ui/textarea";
import type { ChatMessage } from "../schemas/chatSchema";

const MAX_CHARS = 4000;

interface ComposerProps {
  replyTo: ChatMessage | null;
  editing: ChatMessage | null;
  pending: boolean;
  onCancel: () => void;
  /** Resolves true when sent, so the box clears only then. */
  onSubmit: (body: string) => Promise<boolean>;
}

/** Enter sends, Shift+Enter is a new line. Reply/edit show a banner above. */
export function Composer({ replyTo, editing, pending, onCancel, onSubmit }: ComposerProps) {
  const [text, setText] = useState("");
  const field = useRef<HTMLTextAreaElement>(null);

  useEffect(() => {
    if (editing) setText(editing.body);
    if (editing || replyTo) field.current?.focus();
  }, [editing, replyTo]);

  const submit = async () => {
    const body = text.trim();
    if (!body || pending) return;
    if (await onSubmit(body)) setText("");
  };
  const cancel = () => {
    if (editing) setText("");
    onCancel();
  };

  const banner = editing
    ? { title: "Editing message", text: editing.body }
    : replyTo
      ? { title: `Replying to ${replyTo.senderName}`, text: replyTo.body }
      : null;

  return (
    <div className="border-t p-3">
      {banner && (
        <div className="mb-2 flex items-start gap-2 rounded-lg bg-muted/60 px-3 py-2 text-xs">
          <div className="min-w-0 flex-1">
            <p className="font-medium">{banner.title}</p>
            <p className="truncate text-muted-foreground">{banner.text}</p>
          </div>
          <Button size="icon" variant="ghost" className="size-6" onClick={cancel} aria-label="Cancel">
            <X />
          </Button>
        </div>
      )}
      <div className="flex items-end gap-2">
        <Textarea
          ref={field}
          value={text}
          maxLength={MAX_CHARS}
          rows={1}
          placeholder="Type a message"
          className="max-h-40 min-h-11 resize-none rounded-xl px-4"
          onChange={(event) => setText(event.target.value)}
          onKeyDown={(event) => {
            if (event.key === "Enter" && !event.shiftKey && !event.nativeEvent.isComposing) {
              event.preventDefault();
              void submit();
            } else if (event.key === "Escape" && banner) {
              cancel();
            }
          }}
        />
        <Button onClick={() => void submit()} className="h-11" disabled={!text.trim()} loading={pending} aria-label="Send">
          <SendHorizontal /> {editing ? "Save" : "Send"}
        </Button>
      </div>
    </div>
  );
}

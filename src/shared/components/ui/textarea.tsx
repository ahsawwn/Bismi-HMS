import * as React from "react";

import { cn } from "@/shared/lib/utils";

/** Grows with its content from 5rem to 10rem, then scrolls (CSS `field-sizing`). */
const Textarea = React.forwardRef<
  HTMLTextAreaElement,
  React.ComponentProps<"textarea">
>(({ className, ...props }, ref) => (
  <textarea
    ref={ref}
    data-slot="textarea"
    className={cn(
      "flex field-sizing-content max-h-40 min-h-20 w-full resize-none overflow-y-auto rounded-lg border border-input field-surface px-3.5 py-2.5 text-sm transition-[color,box-shadow] outline-none placeholder:text-muted-foreground/70 dark:bg-input/30",
      "focus-visible:border-transparent focus-visible:ring-2 focus-visible:ring-ring",
      "disabled:cursor-not-allowed disabled:opacity-50",
      "aria-invalid:border-destructive aria-invalid:focus-visible:ring-destructive",
      className
    )}
    {...props}
  />
));
Textarea.displayName = "Textarea";

export { Textarea };

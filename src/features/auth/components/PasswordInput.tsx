import { forwardRef, useState, type ComponentProps, type KeyboardEvent } from "react";
import { Eye, EyeOff, LockKeyhole } from "lucide-react";

import { Input } from "@/shared/components/ui/input";
import { cn } from "@/shared/lib/utils";

/** Password field with a lock icon, show/hide, and a Caps Lock warning. */
export const PasswordInput = forwardRef<HTMLInputElement, Omit<ComponentProps<"input">, "type">>(
  ({ className, onBlur, ...props }, ref) => {
    const [visible, setVisible] = useState(false);
    const [capsLock, setCapsLock] = useState(false);
    const trackCapsLock = (event: KeyboardEvent) => setCapsLock(event.getModifierState("CapsLock"));

    return (
      <div className="space-y-1.5">
        <div className="relative">
          <LockKeyhole
            className="pointer-events-none absolute top-1/2 left-3.5 size-4.5 -translate-y-1/2 text-muted-foreground"
            aria-hidden="true"
          />
          <Input
            ref={ref}
            type={visible ? "text" : "password"}
            autoCapitalize="none"
            autoCorrect="off"
            spellCheck={false}
            className={cn("h-12 pr-12 pl-11", className)}
            onKeyDown={trackCapsLock}
            onKeyUp={trackCapsLock}
            onBlur={(event) => {
              setCapsLock(false);
              onBlur?.(event);
            }}
            {...props}
          />
          <button
            type="button"
            aria-label={visible ? "Hide password" : "Show password"}
            aria-pressed={visible}
            onClick={() => setVisible((current) => !current)}
            className="absolute top-1/2 right-1 flex size-10 -translate-y-1/2 items-center justify-center rounded-md text-muted-foreground outline-none hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring"
          >
            {visible ? <EyeOff className="size-4.5" /> : <Eye className="size-4.5" />}
          </button>
        </div>
        {capsLock && <p role="status" className="text-xs text-muted-foreground">Caps Lock is on</p>}
      </div>
    );
  },
);
PasswordInput.displayName = "PasswordInput";

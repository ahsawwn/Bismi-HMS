import * as React from "react"
import { Dialog as DialogPrimitive } from "radix-ui"

import { Button } from "@/shared/components/ui/button"
import { cn } from "@/shared/lib/utils"

/** Top band: 24px padding, bottom border, never scrolls. */
function DialogHeader({ className, ...props }: React.ComponentProps<"div">) {
  return (
    <div
      data-slot="dialog-header"
      className={cn(
        "flex shrink-0 flex-col gap-1.5 border-b p-6 pr-16 text-left max-md:px-4 max-md:py-4 short:py-4",
        className
      )}
      {...props}
    />
  )
}

/** The only scrolling region. Children are stacked with 16px gaps. */
function DialogBody({ className, ...props }: React.ComponentProps<"div">) {
  return (
    <div
      data-slot="dialog-body"
      className={cn(
        "max-h-[calc(100dvh-12rem)] min-h-0 flex-1 space-y-4 overflow-y-auto overscroll-contain p-6 max-md:p-4 short:py-4",
        className
      )}
      {...props}
    />
  )
}

/**
 * Bottom band, right-aligned: [Cancel] (outline) + one primary or destructive
 * action. Never more than two primary-tier buttons.
 */
function DialogFooter({
  className,
  showCloseButton = false,
  children,
  ...props
}: React.ComponentProps<"div"> & {
  showCloseButton?: boolean
}) {
  return (
    <div
      data-slot="dialog-footer"
      className={cn(
        "flex shrink-0 flex-col-reverse gap-2 border-t bg-card px-6 py-4 max-md:px-4 short:py-3 pb-[max(1rem,env(safe-area-inset-bottom))] sm:flex-row sm:justify-end",
        className
      )}
      {...props}
    >
      {children}
      {showCloseButton && (
        <DialogPrimitive.Close asChild>
          <Button variant="outline">Close</Button>
        </DialogPrimitive.Close>
      )}
    </div>
  )
}

function DialogTitle({
  className,
  ...props
}: React.ComponentProps<typeof DialogPrimitive.Title>) {
  return (
    <DialogPrimitive.Title
      data-slot="dialog-title"
      className={cn("text-xl leading-tight font-semibold tracking-tight", className)}
      {...props}
    />
  )
}

function DialogDescription({
  className,
  ...props
}: React.ComponentProps<typeof DialogPrimitive.Description>) {
  return (
    <DialogPrimitive.Description
      data-slot="dialog-description"
      className={cn("text-sm text-muted-foreground", className)}
      {...props}
    />
  )
}

export { DialogBody, DialogDescription, DialogFooter, DialogHeader, DialogTitle }

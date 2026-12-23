"use client"

import * as React from "react"
import { cn } from "@/shared/lib/utils"
import { XIcon } from "lucide-react"
import { Dialog as DialogPrimitive } from "radix-ui"

import {
  DialogBody,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/shared/components/ui/dialog-sections"

function Dialog({
  ...props
}: React.ComponentProps<typeof DialogPrimitive.Root>) {
  return <DialogPrimitive.Root data-slot="dialog" {...props} />
}

function DialogTrigger({
  ...props
}: React.ComponentProps<typeof DialogPrimitive.Trigger>) {
  return <DialogPrimitive.Trigger data-slot="dialog-trigger" {...props} />
}

function DialogPortal({
  ...props
}: React.ComponentProps<typeof DialogPrimitive.Portal>) {
  return <DialogPrimitive.Portal data-slot="dialog-portal" {...props} />
}

function DialogClose({
  ...props
}: React.ComponentProps<typeof DialogPrimitive.Close>) {
  return <DialogPrimitive.Close data-slot="dialog-close" {...props} />
}

const DialogOverlay = React.forwardRef<
  React.ElementRef<typeof DialogPrimitive.Overlay>,
  React.ComponentPropsWithoutRef<typeof DialogPrimitive.Overlay>
>(({ className, ...props }, ref) => {
  return (
    <DialogPrimitive.Overlay
      ref={ref}
      data-slot="dialog-overlay"
      className={cn(
        "fixed inset-0 z-50 bg-black/50 data-[state=open]:animate-dialog-fade-in data-[state=closed]:animate-dialog-fade-out motion-reduce:animate-none",
        className
      )}
      {...props}
    />
  )
})
DialogOverlay.displayName = "DialogOverlay"

/**
 * Width tiers. No size ⇒ `form` (max-w-2xl).
 * confirm 448px · sm 512px (small forms) · form 672px · complex 896px · wizard 1152px.
 */
const DIALOG_SIZES = {
  confirm: "sm:max-w-md",
  sm: "sm:max-w-lg",
  form: "sm:max-w-2xl",
  complex: "sm:max-w-4xl",
  wizard: "sm:max-w-6xl",
} as const

export type DialogSize = keyof typeof DIALOG_SIZES

type DialogContentProps = React.ComponentProps<typeof DialogPrimitive.Content> & {
  showCloseButton?: boolean
  size?: DialogSize
  /** Blocks Esc, outside clicks and ✕ — set while a submit is in flight. */
  preventClose?: boolean
}

/**
 * Header / Body / Footer column. Only `DialogBody` scrolls; header and footer
 * stay put. A direct `<form>` child is laid out as the same column, so
 * `<form><DialogBody/><DialogFooter/></form>` works. Outside clicks never
 * close a dialog that holds a form — only confirmations close that way.
 */
function DialogContent({
  className,
  children,
  showCloseButton = true,
  size = "form",
  preventClose = false,
  onEscapeKeyDown,
  onInteractOutside,
  ...props
}: DialogContentProps) {
  const contentRef = React.useRef<HTMLDivElement>(null)

  return (
    <DialogPortal data-slot="dialog-portal">
      <DialogOverlay />
      <DialogPrimitive.Content
        ref={contentRef}
        data-slot="dialog-content"
        className={cn(
          "fixed top-[50%] left-[50%] z-50 flex max-h-[calc(100dvh-2rem)] short:max-h-[calc(100dvh-1rem)] w-full max-w-[calc(100%-2rem)] translate-x-[-50%] translate-y-[-50%] flex-col overflow-hidden rounded-xl border bg-card shadow-elevated outline-none",
          "data-[state=open]:animate-dialog-in data-[state=closed]:animate-dialog-fade-out motion-reduce:animate-none",
          "[&>form]:flex [&>form]:min-h-0 [&>form]:flex-1 [&>form]:flex-col",
          DIALOG_SIZES[size],
          className
        )}
        onEscapeKeyDown={(event) => {
          if (preventClose) event.preventDefault()
          onEscapeKeyDown?.(event)
        }}
        onInteractOutside={(event) => {
          if (preventClose || contentRef.current?.querySelector("form")) event.preventDefault()
          onInteractOutside?.(event)
        }}
        {...props}
      >
        {children}
        {showCloseButton && (
          <DialogPrimitive.Close
            data-slot="dialog-close"
            disabled={preventClose}
            className="absolute top-4 right-4 flex size-9 items-center justify-center rounded-md text-muted-foreground opacity-70 ring-offset-background transition-opacity hover:bg-accent hover:opacity-100 focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:outline-hidden disabled:pointer-events-none pointer-coarse:size-11 pointer-coarse:top-1.5 pointer-coarse:right-1.5 [&_svg]:pointer-events-none [&_svg]:shrink-0 [&_svg:not([class*='size-'])]:size-4"
          >
            <XIcon />
            <span className="sr-only">Close</span>
          </DialogPrimitive.Close>
        )}
      </DialogPrimitive.Content>
    </DialogPortal>
  )
}

export {
  Dialog,
  DialogBody,
  DialogClose,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogOverlay,
  DialogPortal,
  DialogTitle,
  DialogTrigger,
}

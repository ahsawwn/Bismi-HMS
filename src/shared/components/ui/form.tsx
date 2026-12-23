import * as React from "react"
import { CircleAlert } from "lucide-react"

import { Label } from "@/shared/components/ui/label"
import { cn } from "@/shared/lib/utils"

/** One field: label, control, description/error, stacked 6px apart. */
function FormField({ className, ...props }: React.ComponentProps<"div">) {
  return <div data-slot="form-field" className={cn("flex flex-col gap-1.5", className)} {...props} />
}

/** Two related fields side by side (stacked on phones). */
function FormRow({ className, ...props }: React.ComponentProps<"div">) {
  return <div data-slot="form-row" className={cn("grid gap-4 sm:grid-cols-2", className)} {...props} />
}

/** Label with a small red dot for required fields — never an asterisk. */
function FormLabel({
  required,
  children,
  ...props
}: React.ComponentProps<typeof Label> & { required?: boolean }) {
  return (
    <Label {...props}>
      {children}
      {required && (
        <>
          <span aria-hidden="true" className="size-1.5 shrink-0 rounded-full bg-destructive" />
          <span className="sr-only">(required)</span>
        </>
      )}
    </Label>
  )
}

function FormDescription({ className, ...props }: React.ComponentProps<"p">) {
  return <p data-slot="form-description" className={cn("text-xs text-muted-foreground", className)} {...props} />
}

/** Field error under the control. Renders nothing without a message. */
function FormMessage({
  className,
  children,
  message,
  ...props
}: React.ComponentProps<"p"> & { message?: React.ReactNode }) {
  const body = message ?? children
  if (body === undefined || body === null || body === false || body === "") return null
  return (
    <p
      role="alert"
      data-slot="form-message"
      className={cn("mt-1.5 flex items-start gap-1.5 text-sm text-destructive", className)}
      {...props}
    >
      <CircleAlert aria-hidden="true" className="mt-0.5 size-3.5 shrink-0" />
      <span>{body}</span>
    </p>
  )
}

/** Same as `FormMessage`, with the `{ message }` signature older forms use. */
function FieldError({ message, className }: { message?: string; className?: string }) {
  return <FormMessage message={message} className={className} />
}

type SubmitState = { isError: boolean; error: unknown; submittedAt: number }

/**
 * Destructive banner at the top of a form body for a failed submit. Pass the
 * submit mutation (or several, e.g. create + update): only failures submitted
 * while this banner is mounted show, so a reopened dialog starts clean. The
 * toast from `onError` stays as well.
 */
function FormErrorBanner({
  mutation,
  className,
}: {
  mutation: SubmitState | SubmitState[]
  className?: string
}) {
  const [mountedAt] = React.useState(() => Date.now())
  const ref = React.useRef<HTMLDivElement>(null)
  const failed = (Array.isArray(mutation) ? mutation : [mutation])
    .filter((m) => m.isError && m.submittedAt >= mountedAt)
    .sort((a, b) => b.submittedAt - a.submittedAt)[0]
  const message = failed
    ? failed.error instanceof Error ? failed.error.message : String(failed.error)
    : null

  React.useEffect(() => {
    if (message) ref.current?.scrollIntoView({ block: "nearest" })
  }, [message, failed?.submittedAt])

  if (!message) return null
  return (
    <div
      ref={ref}
      role="alert"
      data-slot="form-error-banner"
      className={cn(
        "flex items-start gap-2 rounded-lg border border-destructive/50 bg-destructive/10 px-3 py-2.5 text-sm text-destructive",
        className
      )}
    >
      <CircleAlert aria-hidden="true" className="mt-0.5 size-4 shrink-0" />
      <span>{message}</span>
    </div>
  )
}

export { FieldError, FormDescription, FormErrorBanner, FormField, FormLabel, FormMessage, FormRow }

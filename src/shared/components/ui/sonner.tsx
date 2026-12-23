import {
  CircleCheckIcon,
  InfoIcon,
  OctagonXIcon,
  TriangleAlertIcon,
} from "lucide-react"
import { useTheme } from "next-themes"
import { useSyncExternalStore } from "react"
import { Toaster as Sonner, toast, type ToasterProps } from "sonner"

/* Successes leave after 2s; failures stay 5s. Set once here so every
   `toast.success` / `toast.error` call site inherits it. */
const baseSuccess = toast.success
const baseError = toast.error
toast.success = (message, data) => baseSuccess(message, { duration: 2000, ...data })
toast.error = (message, data) => baseError(message, { duration: 5000, ...data })

const DESKTOP = "(min-width: 768px)"
function useIsDesktop() {
  return useSyncExternalStore(
    (onChange) => {
      const query = window.matchMedia(DESKTOP)
      query.addEventListener("change", onChange)
      return () => query.removeEventListener("change", onChange)
    },
    () => window.matchMedia(DESKTOP).matches,
    () => true
  )
}

const Toaster = ({ ...props }: ToasterProps) => {
  const { resolvedTheme } = useTheme()
  const desktop = useIsDesktop()
  return (
    <Sonner
      theme={(resolvedTheme === "dark" ? "dark" : "light") as ToasterProps["theme"]}
      position={desktop ? "bottom-center" : "top-center"}
      /* Clears the 72px dock. */
      offset={desktop ? { bottom: 84 } : undefined}
      duration={4000}
      visibleToasts={4}
      closeButton
      richColors
      className="toaster group"
      icons={{
        success: <CircleCheckIcon className="size-4" />,
        info: <InfoIcon className="size-4" />,
        warning: <TriangleAlertIcon className="size-4" />,
        error: <OctagonXIcon className="size-4" />,
      }}
      style={
        {
          "--normal-bg": "var(--popover)",
          "--normal-text": "var(--popover-foreground)",
          "--normal-border": "var(--border)",
          "--border-radius": "var(--radius)",
        } as React.CSSProperties
      }
      {...props}
    />
  )
}

export { Toaster }

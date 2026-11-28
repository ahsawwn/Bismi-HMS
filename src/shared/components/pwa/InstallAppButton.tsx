import { Download } from "lucide-react";

import { Button } from "@/shared/components/ui/button";
import { useInstallPrompt } from "@/shared/hooks/useInstallPrompt";

interface InstallAppButtonProps {
  className?: string;
}

/** Shown only when the browser has offered a deferred install prompt. */
export function InstallAppButton({ className }: InstallAppButtonProps) {
  const { canInstall, install } = useInstallPrompt();
  if (!canInstall) return null;

  return (
    <Button type="button" variant="outline" className={className} onClick={() => void install()}>
      <Download className="size-4" aria-hidden="true" /> Install app
    </Button>
  );
}

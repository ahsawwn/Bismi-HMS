import { useState } from "react";
import { toast } from "sonner";

import {
  useCancelToken,
  useMarkTokenDone,
  useRecallToken,
  useSkipToken,
  useUnskipToken,
} from "./useQueue";
import type { VisitToken } from "../schemas/queueSchema";

export type QueueMutationAction =
  | "recall"
  | "done"
  | "skip"
  | "unskip"
  | "cancel";

interface Callbacks {
  onSuccess: (token: VisitToken) => void;
  onError: (error: Error) => void;
  onSettled: () => void;
}

/** One place for queue mutations, toasts and the custom cancel-reason dialog. */
export function useQueueActions() {
  const [busyId, setBusyId] = useState<number | null>(null);
  const [cancelling, setCancelling] = useState<VisitToken | null>(null);
  const recall = useRecallToken();
  const done = useMarkTokenDone();
  const skip = useSkipToken();
  const unskip = useUnskipToken();
  const cancel = useCancelToken();

  function callbacks(action: QueueMutationAction): Callbacks {
    return {
      onSuccess: (token) => toast.success(`${token.tokenLabel} ${action}`),
      onError: (error) => toast.error(error.message),
      onSettled: () => setBusyId(null),
    };
  }

  function run(action: QueueMutationAction, token: VisitToken): void {
    if (action === "cancel") {
      setCancelling(token);
      return;
    }
    setBusyId(token.id);
    const events = callbacks(action);
    switch (action) {
      case "recall":
        recall.mutate(token.id, events);
        break;
      case "done":
        done.mutate(token.id, events);
        break;
      case "skip":
        skip.mutate(token.id, events);
        break;
      case "unskip":
        unskip.mutate(token.id, events);
        break;
    }
  }

  function confirmCancel(reason: string): void {
    if (!cancelling) return;
    setBusyId(cancelling.id);
    cancel.mutate(
      { id: cancelling.id, reason },
      {
        ...callbacks("cancel"),
        onSuccess: () => {
          toast.success(`${cancelling.tokenLabel} cancelled`);
          setCancelling(null);
        },
      },
    );
  }

  return {
    busyId,
    cancelling,
    run,
    confirmCancel,
    clearCancel: () => setCancelling(null),
    pending:
      recall.isPending || done.isPending || skip.isPending || unskip.isPending || cancel.isPending,
  };
}

import { useEffect, useRef, useState } from "react";
import type { UseFormReturn } from "react-hook-form";

import type { SaveConsultationInput } from "../schemas/consultationSchema";

/** Idle time after the last keystroke before a silent draft save. */
const AUTOSAVE_IDLE_MS = 20_000;

/**
 * Silently saves a draft once the form has been dirty and idle for 20s.
 * The interval is long on purpose: every draft save writes an audit row.
 * Returns the last-saved time and a seconds-ago label that ticks every 5s.
 */
export function useConsultationAutosave({
  form,
  enabled,
  saveDraft,
}: {
  form: UseFormReturn<SaveConsultationInput>;
  enabled: boolean;
  saveDraft: (silent: boolean) => void;
}) {
  const [lastSavedAt, setLastSavedAt] = useState<number | null>(null);
  const [now, setNow] = useState(() => Date.now());
  const timer = useRef<number | null>(null);
  const saveRef = useRef(saveDraft);
  saveRef.current = saveDraft;

  useEffect(() => {
    if (!enabled) return;
    const subscription = form.watch(() => {
      if (timer.current) window.clearTimeout(timer.current);
      timer.current = window.setTimeout(() => {
        if (form.formState.isDirty) saveRef.current(true);
      }, AUTOSAVE_IDLE_MS);
    });
    return () => {
      subscription.unsubscribe();
      if (timer.current) window.clearTimeout(timer.current);
    };
  }, [enabled, form]);

  useEffect(() => {
    if (lastSavedAt === null) return;
    const id = window.setInterval(() => setNow(Date.now()), 5_000);
    return () => window.clearInterval(id);
  }, [lastSavedAt]);

  const seconds = lastSavedAt === null ? null : Math.max(0, Math.round((now - lastSavedAt) / 1000));
  const label =
    seconds === null
      ? null
      : seconds < 60
        ? `Last saved ${seconds}s ago`
        : `Last saved ${Math.floor(seconds / 60)}m ago`;

  function markSaved() {
    const at = Date.now();
    setLastSavedAt(at);
    setNow(at);
  }

  return { label, markSaved };
}

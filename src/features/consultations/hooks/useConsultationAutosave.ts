import { useCallback, useEffect, useRef, useState, type FocusEvent } from "react";
import type { UseFormReturn } from "react-hook-form";

import type { SaveConsultationInput } from "../schemas/consultationSchema";

/** Idle time after the last keystroke before a silent draft save. */
const AUTOSAVE_IDLE_MS = 20_000;

/**
 * Silently saves a draft once the form has been dirty and idle for 20s, and
 * straight away when a field loses focus or the app goes to the background
 * (phones: the soft keyboard closes, or the doctor switches apps).
 * Only unsaved edits trigger a save: every draft save writes an audit row.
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
        timer.current = null;
        if (form.formState.isDirty) saveRef.current(true);
      }, AUTOSAVE_IDLE_MS);
    });
    return () => {
      subscription.unsubscribe();
      if (timer.current) window.clearTimeout(timer.current);
    };
  }, [enabled, form]);

  /** Saves now if there are edits the idle timer has not saved yet. */
  const flush = useCallback(() => {
    if (!enabled || timer.current === null) return;
    window.clearTimeout(timer.current);
    timer.current = null;
    if (form.formState.isDirty) saveRef.current(true);
  }, [enabled, form]);

  useEffect(() => {
    const onHide = () => {
      if (document.visibilityState === "hidden") flush();
    };
    document.addEventListener("visibilitychange", onHide);
    return () => document.removeEventListener("visibilitychange", onHide);
  }, [flush]);

  /**
   * Focus moving to the action bar is skipped: that button saves on its own,
   * and a silent save in flight would make it ignore the tap.
   */
  const flushOnBlur = useCallback(
    (event: FocusEvent) => {
      const next = event.relatedTarget;
      if (next instanceof Element && next.closest('[data-slot="dialog-footer"]')) return;
      flush();
    },
    [flush],
  );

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

  return { label, markSaved, flushOnBlur };
}

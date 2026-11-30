import { useCallback, useEffect, useRef, useState, type FocusEvent } from "react";
import type { UseFormReturn } from "react-hook-form";

import type { SaveConsultationInput } from "../schemas/consultationSchema";

/** Idle time after the last keystroke before a silent draft save. */
const AUTOSAVE_IDLE_MS = 20_000;
/** Viewport growth that means the soft keyboard closed (keyboards are 250px+). */
const KEYBOARD_CLOSE_PX = 120;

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
  saving,
  replay,
}: {
  form: UseFormReturn<SaveConsultationInput>;
  enabled: boolean;
  saveDraft: (silent: boolean) => void;
  /** A save is in flight; a manual tap made now is replayed when it settles. */
  saving: boolean;
  /** Runs Save draft (`false`) or Complete consult (`true`). */
  replay: (complete: boolean) => void;
}) {
  const [lastSavedAt, setLastSavedAt] = useState<number | null>(null);
  const [now, setNow] = useState(() => Date.now());
  const timer = useRef<number | null>(null);
  const saveRef = useRef(saveDraft);
  saveRef.current = saveDraft;
  const replayRef = useRef(replay);
  replayRef.current = replay;
  const queued = useRef<boolean | null>(null);

  // Seen on Android: closing the keyboard autosaves, and a Complete tap that
  // lands before that save settles used to be dropped. Replay it instead.
  useEffect(() => {
    if (saving || queued.current === null) return;
    const complete = queued.current;
    queued.current = null;
    replayRef.current(complete);
  }, [saving]);
  const queueTap = useCallback((complete: boolean) => {
    queued.current = complete;
  }, []);

  /** (Re)starts the idle timer; also used after a failed save (Wi-Fi drop). */
  const arm = useCallback(() => {
    if (!enabled) return;
    if (timer.current) window.clearTimeout(timer.current);
    timer.current = window.setTimeout(() => {
      timer.current = null;
      if (form.formState.isDirty) saveRef.current(true);
    }, AUTOSAVE_IDLE_MS);
  }, [enabled, form]);

  useEffect(() => {
    if (!enabled) return;
    const subscription = form.watch(arm);
    return () => {
      subscription.unsubscribe();
      if (timer.current) window.clearTimeout(timer.current);
    };
  }, [arm, enabled, form]);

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

  // Android: closing the soft keyboard with Back or its hide key keeps the
  // field focused, so no blur fires. The viewport growing back is the signal.
  useEffect(() => {
    const viewport = window.visualViewport;
    if (!viewport) return;
    let last = viewport.height;
    let debounce: number | null = null;
    const onResize = () => {
      const grew = viewport.height - last > KEYBOARD_CLOSE_PX;
      last = viewport.height;
      if (!grew) return;
      if (debounce) window.clearTimeout(debounce);
      debounce = window.setTimeout(flush, 300);
    };
    viewport.addEventListener("resize", onResize);
    return () => {
      viewport.removeEventListener("resize", onResize);
      if (debounce) window.clearTimeout(debounce);
    };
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

  return { label, markSaved, flushOnBlur, queueTap, retryLater: arm };
}

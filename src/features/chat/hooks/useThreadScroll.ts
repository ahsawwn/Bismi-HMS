import { useCallback, useLayoutEffect, useRef, useState } from "react";

interface ThreadScrollOptions {
  /** Newest message id currently loaded. */
  lastId: number | null;
  /** Total loaded messages (changes when an older page arrives). */
  count: number;
  hasOlder: boolean;
  loadingOlder: boolean;
  loadOlder: () => Promise<unknown>;
  ownLastId: boolean;
}

const NEAR = 120;

/**
 * Thread scrolling: start at the bottom, stay pinned to it while the reader is
 * there (or just sent), keep the reader's place when an older page is
 * prepended, and load older pages near the top.
 */
export function useThreadScroll({ lastId, count, hasOlder, loadingOlder, loadOlder, ownLastId }: ThreadScrollOptions) {
  const ref = useRef<HTMLDivElement>(null);
  const pinned = useRef(true);
  const prepend = useRef<number | null>(null);
  const seenLast = useRef<number | null>(null);
  const [highlight, setHighlight] = useState<number | null>(null);
  // The jump loop awaits pages, so it reads the latest paging state from here.
  const paging = useRef({ hasOlder, loadingOlder, loadOlder });
  paging.current = { hasOlder, loadingOlder, loadOlder };

  useLayoutEffect(() => {
    const box = ref.current;
    if (!box) return;
    if (prepend.current !== null) {
      box.scrollTop += box.scrollHeight - prepend.current;
      prepend.current = null;
    } else if (lastId !== seenLast.current && (pinned.current || ownLastId)) {
      box.scrollTop = box.scrollHeight;
    }
    seenLast.current = lastId;
  }, [lastId, count, ownLastId]);

  const older = useCallback(async () => {
    const box = ref.current;
    const { hasOlder: more, loadingOlder: busy, loadOlder: load } = paging.current;
    if (!box || !more || busy) return false;
    prepend.current = box.scrollHeight;
    await load();
    return true;
  }, []);

  const onScroll = useCallback(() => {
    const box = ref.current;
    if (!box) return;
    pinned.current = box.scrollHeight - box.scrollTop - box.clientHeight < NEAR;
    if (box.scrollTop < NEAR) void older();
  }, [older]);

  /** Scrolls to a message, loading older pages (up to 10) until it is there. */
  const jumpTo = useCallback(
    async (messageId: number) => {
      for (let attempt = 0; attempt <= 10; attempt += 1) {
        const node = document.getElementById(`chat-msg-${messageId}`);
        if (node) {
          node.scrollIntoView({ block: "center", behavior: "smooth" });
          setHighlight(messageId);
          window.setTimeout(() => setHighlight((current) => (current === messageId ? null : current)), 1600);
          return;
        }
        if (!(await older())) return;
        await new Promise((resolve) => requestAnimationFrame(resolve));
      }
    },
    [older],
  );

  return { ref, onScroll, jumpTo, highlight, atBottom: () => pinned.current };
}

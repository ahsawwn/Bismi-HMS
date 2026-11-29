import { useCallback, useEffect, useState } from "react";

const STORAGE_KEY = "sidebar.collapsed";
/** Below this width the sidebar always shows expanded (the lg breakpoint). */
const MIN_COLLAPSE_WIDTH = 1024;

function isNarrow(): boolean {
  return typeof window !== "undefined" && window.innerWidth < MIN_COLLAPSE_WIDTH;
}

function readCollapsed(): boolean {
  if (isNarrow()) return false;
  try {
    return window.localStorage.getItem(STORAGE_KEY) === "true";
  } catch {
    return false;
  }
}

function persistCollapsed(collapsed: boolean): void {
  try {
    window.localStorage.setItem(STORAGE_KEY, String(collapsed));
  } catch {
    // Collapse state is a convenience; ignore unavailable storage.
  }
}

/**
 * Desktop sidebar collapse state: persisted to localStorage, reset to expanded when
 * the viewport drops below 1024px, toggled with Ctrl+B / Cmd+B.
 */
export function useSidebarCollapsed() {
  const [collapsed, setCollapsed] = useState(readCollapsed);

  const update = useCallback((next: boolean) => {
    const value = next && !isNarrow();
    setCollapsed(value);
    persistCollapsed(value);
  }, []);

  const toggle = useCallback(() => {
    setCollapsed((current) => {
      const value = !current && !isNarrow();
      persistCollapsed(value);
      return value;
    });
  }, []);

  useEffect(() => {
    function onResize() {
      if (isNarrow()) update(false);
    }
    function onKeyDown(event: KeyboardEvent) {
      if ((event.ctrlKey || event.metaKey) && !event.altKey && !event.shiftKey && event.key.toLowerCase() === "b") {
        event.preventDefault();
        toggle();
      }
    }
    window.addEventListener("resize", onResize);
    window.addEventListener("keydown", onKeyDown);
    return () => {
      window.removeEventListener("resize", onResize);
      window.removeEventListener("keydown", onKeyDown);
    };
  }, [toggle, update]);

  return { collapsed, toggle };
}

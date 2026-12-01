/**
 * Copies text. Plain-http LAN pages have no clipboard API, so they fall back
 * to selecting a hidden field; it must sit inside an open dialog, whose focus
 * trap would otherwise take the selection away.
 */
export async function copyText(text: string): Promise<boolean> {
  if (window.isSecureContext && navigator.clipboard) {
    try {
      await navigator.clipboard.writeText(text);
      return true;
    } catch {
      // Permission denied: try the fallback.
    }
  }
  const active = document.activeElement instanceof HTMLElement ? document.activeElement : null;
  const host = active?.closest("[role=dialog]") ?? document.body;
  const field = document.createElement("textarea");
  field.value = text;
  field.style.position = "fixed";
  field.style.opacity = "0";
  host.appendChild(field);
  field.select();
  const copied = document.execCommand("copy");
  field.remove();
  active?.focus();
  return copied;
}

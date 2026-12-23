export const OPEN_COMMAND_PALETTE = "command-palette:open";

/** Opens the palette mounted in the top bar from anywhere in the shell. */
export function openCommandPalette(): void {
  window.dispatchEvent(new Event(OPEN_COMMAND_PALETTE));
}

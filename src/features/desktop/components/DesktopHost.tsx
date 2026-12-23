import { isDesktopShell } from "../api/desktopApi";
import { useTrayEvents } from "../hooks/useTrayEvents";
import { AutostartPrompt } from "./AutostartPrompt";

/** Desktop-shell side effects mounted once inside the router (RootLayout). */
export function DesktopHost() {
  useTrayEvents();
  return isDesktopShell() ? <AutostartPrompt /> : null;
}

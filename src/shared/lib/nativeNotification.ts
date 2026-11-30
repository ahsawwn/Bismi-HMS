import { isAndroidApp } from "./platform";
import { invokeCommand } from "./tauri";

/**
 * Turns Android's background listener (`NotificationStreamService`) on at
 * sign-in and off at sign-out. It reads the server URL and token itself and
 * shows the notifications; elsewhere this does nothing. Uses `invokeCommand`
 * rather than `deviceCommand` because `session.ts` (below `api.ts`) calls it.
 */
export async function setNotificationListener(enabled: boolean): Promise<void> {
  if (!isAndroidApp()) return;
  const result = await invokeCommand<boolean>("set_notification_listener", { enabled });
  if (!result.ok) throw new Error(result.error.message);
}

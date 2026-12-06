import { useGuardedClose } from "@/shared/hooks/useGuardedClose";

type DirtySource = boolean | { formState: { isDirty: boolean } };

/**
 * Close guard for a form dialog. Pass the react-hook-form instance (or a dirty
 * flag) and the function that really closes. Spread `contentProps` on
 * `DialogContent`, route `onOpenChange(false)` and Cancel through
 * `requestClose`, and render `confirm` next to the dialog. Esc / ✕ / Cancel on
 * a dirty form ask "Discard changes?" instead of closing.
 */
export function useDirtyGuard(form: DirtySource, close: () => void) {
  const dirty = typeof form === "boolean" ? form : form.formState.isDirty;
  return useGuardedClose(dirty, close);
}

import { forwardRef, type ComponentProps } from "react";

import { Input } from "./input";

/**
 * The only money input in the app. Accepts rupees (decimals allowed) and
 * stores integer paisa through `moneyInputOptions()`.
 */
export const MoneyInput = forwardRef<HTMLInputElement, ComponentProps<typeof Input>>(
  function MoneyInput(props, ref) {
    return (
      <Input
        ref={ref}
        type="number"
        min="0"
        step="0.01"
        inputMode="decimal"
        {...props}
      />
    );
  },
);

/** react-hook-form register options for a paisa-backed money field. */
export function moneyInputOptions() {
  return {
    setValueAs: (value: unknown) => Math.round(Number(value) * 100),
  };
}

/** Convert stored paisa into the rupee value shown in an input. */
export function rupeesFromPaise(paise: number): string {
  return (paise / 100).toFixed(2);
}

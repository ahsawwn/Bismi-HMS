import { forwardRef, type ComponentProps } from "react";

import { Input } from "./input";

/** Convert a rupee string from an input into integer paisa. */
export function paiseFromRupees(value: unknown): number {
  return Math.round(Number(value) * 100);
}

/** react-hook-form register options for a paisa-backed money field. */
export function moneyInputOptions() {
  return { setValueAs: paiseFromRupees };
}

/** Convert stored paisa into the rupee value shown in an input. */
export function rupeesFromPaise(paise: number): string {
  return (paise / 100).toFixed(2);
}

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

/** Controlled variant for edit forms whose form state is already in paisa. */
export function ControlledMoneyInput({
  value,
  onChange,
  ...props
}: Omit<ComponentProps<typeof Input>, "value" | "onChange"> & {
  value: number;
  onChange: (paise: number) => void;
}) {
  return (
    <MoneyInput
      {...props}
      value={rupeesFromPaise(value)}
      onChange={(event) => onChange(paiseFromRupees(event.target.value))}
    />
  );
}

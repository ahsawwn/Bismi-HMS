# Pharmacy Manual — Bismi Complex Hospital

**Audience:** Pharmacy staff, pharmacy in-charge
**Landing screen:** `/pharmacy` (sidebar **Pharmacy** → **Main Pharmacy**)
**You can also use:** Nothing outside the Pharmacy group
**Read first:** Quick Start §5 (opening a shift)

The pharmacy screen holds the medicine catalog, stock levels, purchases, sales, and
stock corrections. A purchase posts an expense and a sale posts income, so every
movement affects the hospital day book.

---

## 1. Your role and your screens

Pharmacy staff can:

- Add and edit pharmacy items.
- Set purchase price, sale price, reorder level, batch, and expiry.
- Record purchases, sales, adjustments, and returns.
- Read stock movement history.
- Read the low-stock count.

Pharmacy staff cannot:

- Open the front desk, lab, or doctor screens.
- See patient clinical records.
- Edit invoices or daily records.
- Finalise the day book.
- Delete stock movements.

| Task | Screen | Sidebar path |
| --- | --- | --- |
| Items and stock | `/pharmacy` | Pharmacy → Main Pharmacy |
| Movement history | `/pharmacy` → **Movements** tab | Pharmacy → Main Pharmacy |
| Night stock defaults | `/settings/night-pharmacy` | Admin only |

![Screenshot: Pharmacy page with Items and Movements tabs and low-stock cards](screenshots/placeholder.png)

---

## 2. Start of shift

1. Sign in.
2. Confirm the hospital shift is open. If the gate appears, call reception.
3. Open **Pharmacy → Main Pharmacy**.
4. Read the three cards: **Items**, **Low stock**, **Recent movements**.
5. Open the **Items** tab and sort by stock.
6. Check the expiry list for medicines expiring within 30 days.
7. Confirm the cash drawer and receipt printer if the pharmacy collects cash.

![Screenshot: Pharmacy cards showing item count, low stock count, and recent movements](screenshots/placeholder.png)

---

## 3. The item catalog

### 3.1 Add a pharmacy item

1. Open **Pharmacy → Main Pharmacy**.
2. Select **New item**.
3. Enter the **Name**.
4. Enter the **Unit**, for example `tablet`, `bottle`, or `strip`.
5. Enter the **Form**, for example `Tablet` or `Syrup`.
6. Enter the **Strength**, for example `500 mg`.
7. Enter the **Purchase price**.
8. Enter the **Sale price**.
9. Enter the **Opening stock**.
10. Enter the **Reorder level**. The default is 10.
11. Enter the **Batch number**.
12. Enter the **Expiry date**.
13. Leave **Available for sales** ticked unless the item must be blocked.
14. Save the item.

![Screenshot: Add pharmacy item dialog with price, stock, batch, and expiry fields](screenshots/placeholder.png)

**Note:** Prices are entered in rupees and displayed as `Rs 1,234.56`. Do not type
paisa.

**Note:** The sale price must not be lower than the purchase price without written
approval from the manager.

### 3.2 Edit an item

1. In the **Items** tab, open the item row menu.
2. Select the edit action.
3. Change the allowed fields.
4. Save.

Changing the price does not rewrite past movements. Existing sales keep their recorded
amount.

### 3.3 Low stock

An item shows a red **Low** badge when its stock is at or below the reorder level.

1. Read the **Low stock** card on the pharmacy page.
2. Open the **Items** tab.
3. Look for rows with the **Low** badge.
4. Raise a purchase for those items (see §4.1).
5. Tell the pharmacy in-charge if an essential medicine cannot be purchased.

![Screenshot: Item row with a red Low badge at the reorder level](screenshots/placeholder.png)

---

## 4. Stock movements

Every change to stock is a movement. Stock is never edited directly after the item is
created; use a movement so the history stays complete.

### 4.1 Record a purchase

1. Select **Record movement**.
2. In **Item**, select the medicine.
3. In **Movement type**, select **purchase**.
4. Enter the **Quantity**.
5. Enter the **Unit price**.
6. Enter the **Supplier**.
7. Add a **Reason** if the supplier field is not enough.
8. Select **Record movement**.
9. The stock increases and an expense is posted.

![Screenshot: Record stock movement dialog with purchase selected and supplier](screenshots/placeholder.png)

**Note:** A purchase is an expense. It appears in finance and reduces the day's cash
position. Enter the real supplier invoice amount.

### 4.2 Record a sale

1. Select **Record movement**.
2. Select the **Item**.
3. Select **sale** as the movement type.
4. Enter the **Quantity**.
5. Enter the **Unit price** if it differs from the catalog.
6. Enter the **Reason** or reference.
7. Select **Record movement**.
8. The stock decreases and income is posted.

![Screenshot: Sale movement with quantity and unit price](screenshots/placeholder.png)

**Note:** `INSUFFICIENT_STOCK` means the sale quantity is more than the stock on hand.
Check the physical shelf and the movement history before trying again. Do not record a
negative stock correction.

### 4.3 Record an adjustment

Use an adjustment for a physical count difference, damaged stock, or expired stock.

1. Select **Record movement**.
2. Select the **Item**.
3. Select **adjustment**.
4. Enter the quantity. Use the direction required by the form.
5. Enter a **Reason**, for example `Expired — destroyed` or `Count correction`.
6. Select **Record movement**.

![Screenshot: Adjustment movement with a reason field](screenshots/placeholder.png)

**Note:** Every adjustment needs a reason that a supervisor can understand. “Correction”
alone is not enough.

### 4.4 Record a return

1. Select **Record movement**.
2. Select the **Item**.
3. Select **return**.
4. Enter the quantity.
5. Enter the **Reason**, for example `Returned from ward`.
6. Select **Record movement**.

### 4.5 Read movement history

1. Open the **Movements** tab.
2. Read the columns: **When**, **Item**, **Type**, **Qty**, **Amount**, **Note**.
3. Filter by item if the list is long.
4. Compare the running stock with the physical shelf during a count.

![Screenshot: Movements tab with purchase, sale, and adjustment rows](screenshots/placeholder.png)

---

## 5. Batch and expiry control

1. Enter the batch number and expiry date for every purchase.
2. At the start of each week, list items expiring within 30 days.
3. Move short-expiry items to the front of the shelf.
4. Remove expired items from sale and record an **adjustment** with reason `Expired`.
5. Never sell an expired item, even if stock is low.

![Screenshot: Item detail showing batch number and expiry date](screenshots/placeholder.png)

**Note:** The system does not stop a sale automatically because of expiry. The check is
the pharmacy's responsibility.

---

## 6. Night pharmacy

The sidebar item **Night Pharmacy** is marked as a future screen. It does not open a
working page yet.

Default night stock levels are configured by the administrator in **Settings → Night
Pharmacy**. Until the night screen is released, night stock is counted and recorded as
ordinary movements in **Main Pharmacy**.

![Screenshot: Settings Night Pharmacy tab with default stock levels](screenshots/placeholder.png)

---

## 7. End of shift

1. Confirm every sale and purchase made during the shift is recorded.
2. Count the cash drawer if the pharmacy collects cash.
3. Check that no item is at zero stock without a pending purchase.
4. Note short-expiry and out-of-stock items for the handover.
5. Give the handover note to the pharmacy in-charge.

![Screenshot: Pharmacy movements for the shift with a cash total](screenshots/placeholder.png)

---

## 8. Pharmacy rules

1. Never sell a medicine without a recorded movement.
2. Never adjust stock without a reason.
3. Never change a purchase amount after it posts; record a correction instead.
4. Keep the catalog names consistent; duplicate items split the stock.
5. Do not record a sale for a patient who has not paid, unless hospital policy allows
   credit and the supervisor approves.
6. Do not share your login; the audit log records every movement against your user.
7. Report suspected theft or unexplained stock loss to the manager the same day.

**Pharmacy in-charge:** ______
**Hospital manager:** ______

`Contact: ______`

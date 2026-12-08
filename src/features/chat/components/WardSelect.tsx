import { useWards } from "@/features/ipd/hooks/useIpd";
import { IdSelect } from "@/features/ot/components/schedule/IdSelect";

/** Active wards; mounted only for admins choosing a ward group. */
export function WardSelect({ id, value, onChange }: { id: string; value: number | null; onChange: (id: number | null) => void }) {
  const wards = useWards();
  const options = (wards.data ?? []).filter((ward) => ward.active).map((ward) => ({ id: ward.id, label: ward.name }));
  return <IdSelect id={id} value={value} onChange={onChange} options={options} />;
}

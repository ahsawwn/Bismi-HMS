import { useMemo } from "react";
import { format } from "date-fns";

import { QueueDisplayScreen } from "./components/QueueDisplayScreen";
import { useQueueDisplay } from "./hooks/useQueue";

export default function QueueDisplayPage() {
  const filter = useMemo(
    () => ({ businessDate: format(new Date(), "yyyy-MM-dd"), doctorId: null }),
    [],
  );
  const display = useQueueDisplay(filter);

  return (
    <QueueDisplayScreen
      data={display.data}
      isPending={display.isPending}
      isError={display.isError}
      errorMessage={display.error?.message}
      isFetching={display.isFetching}
    />
  );
}

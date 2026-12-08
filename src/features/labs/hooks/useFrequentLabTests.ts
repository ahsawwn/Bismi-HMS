import { useQuery } from "@tanstack/react-query";

import { listFrequentLabTests } from "../api/labFrequentApi";

export function useFrequentLabTests() {
  return useQuery({
    queryKey: ["labs", "frequent"],
    queryFn: listFrequentLabTests,
    staleTime: 5 * 60_000,
  });
}

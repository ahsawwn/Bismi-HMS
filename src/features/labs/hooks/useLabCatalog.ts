import { useMutation, useQueryClient } from "@tanstack/react-query";

import { searchKeys } from "@/features/search/hooks/useGlobalSearch";
import { bulkUpdateLabTests, deleteLabTest, seedCommonLabTests } from "../api/labCatalogApi";
import { labKeys } from "./useLabs";

function useInvalidateCatalog() {
  const queryClient = useQueryClient();
  return () =>
    void Promise.all([
      queryClient.invalidateQueries({ queryKey: labKeys.tests() }),
      queryClient.invalidateQueries({ queryKey: labKeys.profiles() }),
      queryClient.invalidateQueries({ queryKey: searchKeys.all }),
    ]);
}

export function useDeleteLabTest() {
  const onSuccess = useInvalidateCatalog();
  return useMutation({ mutationFn: deleteLabTest, onSuccess });
}

export function useBulkUpdateLabTests() {
  const onSuccess = useInvalidateCatalog();
  return useMutation({ mutationFn: bulkUpdateLabTests, onSuccess });
}

export function useSeedCommonLabTests() {
  const onSuccess = useInvalidateCatalog();
  return useMutation({ mutationFn: seedCommonLabTests, onSuccess });
}

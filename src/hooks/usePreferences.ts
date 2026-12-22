import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import { commands, type Preferences } from "../bindings";

const PREFERENCES_QUERY_KEY = ["preferences"] as const;

export function usePreferences() {
  return useQuery({
    queryKey: PREFERENCES_QUERY_KEY,
    queryFn: () => commands.getPreferences(),
  });
}

export function useSetPreferences() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (preferences: Preferences) => commands.setPreferences(preferences),
    onMutate: async (next) => {
      await queryClient.cancelQueries({ queryKey: PREFERENCES_QUERY_KEY });
      const previous = queryClient.getQueryData<Preferences>(PREFERENCES_QUERY_KEY);
      queryClient.setQueryData(PREFERENCES_QUERY_KEY, next);
      return { previous };
    },
    onError: (_error, _next, context) => {
      queryClient.setQueryData(PREFERENCES_QUERY_KEY, context?.previous);
    },
    onSettled: () => queryClient.invalidateQueries({ queryKey: PREFERENCES_QUERY_KEY }),
  });
}

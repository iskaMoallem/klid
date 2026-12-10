import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import { commands, type ShortcutDraft, type ShortcutId } from "../../bindings";

const SHORTCUTS_QUERY_KEY = ["shortcuts"] as const;

export function useShortcuts() {
  return useQuery({
    queryKey: SHORTCUTS_QUERY_KEY,
    queryFn: () => commands.listShortcuts(),
  });
}

export function useRegistrationFailures() {
  return useQuery({
    queryKey: [...SHORTCUTS_QUERY_KEY, "failures"],
    queryFn: () => commands.listRegistrationFailures(),
  });
}

function useShortcutMutation<TVariables, TResult>(
  mutationFn: (variables: TVariables) => Promise<TResult>,
) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn,
    onSettled: () => queryClient.invalidateQueries({ queryKey: SHORTCUTS_QUERY_KEY }),
  });
}

export function useAddShortcut() {
  return useShortcutMutation((draft: ShortcutDraft) => commands.addShortcut(draft));
}

export function useUpdateShortcut() {
  return useShortcutMutation(({ id, draft }: { id: ShortcutId; draft: ShortcutDraft }) =>
    commands.updateShortcut(id, draft),
  );
}

export function useRemoveShortcut() {
  return useShortcutMutation((id: ShortcutId) => commands.removeShortcut(id));
}

export function useSetShortcutEnabled() {
  return useShortcutMutation(({ id, isEnabled }: { id: ShortcutId; isEnabled: boolean }) =>
    commands.setShortcutEnabled(id, isEnabled),
  );
}

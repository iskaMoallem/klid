import { useQuery } from "@tanstack/react-query";

import { commands } from "../bindings";

export function useSupportedKeys() {
  return useQuery({
    queryKey: ["supportedKeys"],
    queryFn: () => commands.listKeys(),
    staleTime: Infinity,
  });
}

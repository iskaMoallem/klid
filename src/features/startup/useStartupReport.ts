import { useQuery } from "@tanstack/react-query";

import { commands } from "../../bindings";

export function useStartupReport() {
  return useQuery({
    queryKey: ["startupReport"],
    queryFn: () => commands.startupReport(),
    staleTime: Infinity,
  });
}

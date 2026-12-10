import { QueryClientProvider } from "@tanstack/react-query";

import { ShortcutsPage } from "../features/shortcuts/ShortcutsPage";
import { queryClient } from "./queryClient";

export function App() {
  return (
    <QueryClientProvider client={queryClient}>
      <ShortcutsPage />
    </QueryClientProvider>
  );
}

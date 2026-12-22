import { QueryClientProvider } from "@tanstack/react-query";
import { MemoryRouter } from "react-router";

import { queryClient } from "./queryClient";
import { AppShell } from "./shell/AppShell";

export function App() {
  return (
    <QueryClientProvider client={queryClient}>
      <MemoryRouter>
        <AppShell />
      </MemoryRouter>
    </QueryClientProvider>
  );
}

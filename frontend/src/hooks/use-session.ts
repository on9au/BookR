import { createContext, useContext } from "react";
import type { components } from "@/types/api";

// Simple type to define the session state, directly mirriring the API response.
export type SessionState = {
  user: components["schemas"]["User"] | undefined;
  loading: boolean;
  setUser: (user: components["schemas"]["User"] | undefined) => void;
};

// Context to hold the session state. Initialized as undefined to ensure that it must be provided by a provider component.
export const SessionContext = createContext<SessionState | undefined>(undefined);

// Returns the session state from the context.
// Will throw an error if used outside of a SessionProvider.
export function useSession(): SessionState {
  const ctx = useContext(SessionContext);
  if (!ctx) throw new Error("useSession must be used inside <SessionProvider>");
  return ctx;
}

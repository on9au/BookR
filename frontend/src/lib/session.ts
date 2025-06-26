import { createContext, useContext } from "react";
import type { components } from "@/types/api";

export type SessionState = { user: components["schemas"]["User"] | undefined; loading: boolean };

export const SessionContext = createContext<SessionState>({ user: undefined, loading: true });

export const useSession = () => useContext(SessionContext);


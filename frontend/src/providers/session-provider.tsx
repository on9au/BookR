import { client } from "@/lib/api";
import { SessionContext } from "@/hooks/use-session";
import { useEffect, useState } from "react";
import type { components } from "@/types/api";

// SessionProvider component that fetches and stores the user session.
// Used in conjunction with SessionContext found in lib/session.ts
// Central place to manage user session state across the application.
export function SessionProvider({ children }: { children: React.ReactNode }) {

  const [user, setUser] = useState<components["schemas"]["User"] | undefined>(undefined);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    client
      .GET("/auth/session")
      .then((res) => {
        setUser(res.data);
      })
      .catch((err) => {
        console.warn("No session", err);
        setUser(undefined);
      })
      .finally(() => setLoading(false));
  }, []);

  return (
    <SessionContext.Provider value={{ user, setUser, loading }}>
      {children}
    </SessionContext.Provider>
  )
}


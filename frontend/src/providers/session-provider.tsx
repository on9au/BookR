import { $api } from "@/lib/api";
import { SessionContext } from "@/lib/session";

// SessionProvider component that fetches and stores the user session.
// Used in conjunction with SessionContext found in lib/session.ts
// Central place to manage user session state across the application.
export function SessionProvider({ children }: { children: React.ReactNode }) {
  const { data, isLoading } = $api.useQuery(
    "get",
    "/auth/session",
    {},
    {
      retry: false, // 401 Unauthorized are considered errors, we do not want to retry (else, 1.5s useless delay)
      staleTime: 5 * 60 * 1000, // 5 minutes
    }
  );

  return (
    <SessionContext.Provider value={{ user: data, loading: isLoading }}>
      {children}
    </SessionContext.Provider >
  );
}


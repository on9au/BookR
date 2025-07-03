import { $api } from "@/lib/api";
import { SessionContext } from "@/hooks/use-session";

// SessionProvider component that fetches and stores the user session.
// Used in conjunction with SessionContext found in lib/session.ts
// Central place to manage user session state across the application.
export function SessionProvider({ children }: { children: React.ReactNode }) {
  const { data, isLoading, isError } = $api.useQuery(
    "get",
    "/auth/session",
    {},
    {
      retry: false, // 401 Unauthorized are considered errors, we do not want to retry (else, 1.5s useless delay)
      staleTime: 5 * 60 * 1000, // 5 minutes
    }
  );

  if (isLoading) return null; // or a spinner

  return (
    <SessionContext.Provider value={{ user: isError ? undefined : data, loading: isLoading }}>
      {children}
    </SessionContext.Provider >
  );
}


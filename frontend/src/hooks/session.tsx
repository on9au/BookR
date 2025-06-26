import { reactQueryClient } from "@/lib/api";
import { SessionContext } from "@/lib/session";

export function SessionProvider({ children }: { children: React.ReactNode }) {
  const { data, isLoading } = reactQueryClient.useQuery(
    "get",
    "/auth/session",
  );

  return (
    <SessionContext.Provider value={{ user: data, loading: isLoading }}>
      {children}
    </SessionContext.Provider >
  );
}


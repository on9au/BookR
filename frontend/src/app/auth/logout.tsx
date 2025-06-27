import { useLogout } from "@/hooks/use-auth";
import { LoaderCircle } from "lucide-react";
import { useEffect } from "react";

export default function LogoutPage() {
  const logout = useLogout();

  useEffect(() => {
    logout.mutate({ body: undefined });
  }, [logout])

  return (
    <div className="text-center text-2xl font-bold tracking-tight text-primary flex items-center justify-center gap-2 transition-all">
      <LoaderCircle className="h-4 w-4 animate-spin" />
      Logging out...
    </div>
  )
}

import { useSession } from "@/hooks/use-session";

// User greeting component
export default function UserGreeting() {
  // Get user from session hook
  const { user } = useSession();

  // Geet greeting based on time of day
  const getGreeting = () => {
    const hour = new Date().getHours();
    if (hour < 12) return "Morning";
    if (hour < 18) return "Afternoon";
    return "Evening";
  };

  return (
    <h1 className="text-2xl font-bold tracking-tight md:text-3xl">
      Good {getGreeting()}, {user?.name}
    </h1>
  )
}

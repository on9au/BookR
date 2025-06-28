import { Separator } from "@/components/ui/separator";
import UserGreeting from "@/components/user-greeting";

// Student Home Page
export default function HomePage() {
  return (
    <>
      {/* Greeting message */}
      <UserGreeting />
      <Separator orientation="horizontal" />
    </>
  )
}

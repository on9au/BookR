import { Button } from "@/components/ui/button";
import { Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card";
import { Separator } from "@/components/ui/separator";
import UpcomingBookings from "@/components/tables/upcoming-bookings";
import UserGreeting from "@/components/user-greeting";
import { List, Plus } from "lucide-react";
import { Link } from "react-router";

// Student Home Page
export default function HomePage() {
  return (
    <>
      <UserGreeting />
      <Separator orientation="horizontal" />
      <div className="flex flex-col gap-4">
        <Card>
          <CardHeader>
            <CardTitle>Upcoming Bookings</CardTitle>
            <CardDescription>
              Up to 5 bookings
            </CardDescription>
            <CardAction>
              <div className="flex gap-2">
                <Button variant="outline" size="sm" asChild className="max-sm:hidden">
                  <Link to="/student/bookings">
                    <List /> View All Bookings
                  </Link>
                </Button>
                <Button size="sm" asChild>
                  <Link to="/student/bookings/new">
                    <Plus /> New Booking
                  </Link>
                </Button>
              </div>
            </CardAction>
          </CardHeader>
          <CardContent>
            <UpcomingBookings />
          </CardContent>
        </Card>
      </div>
    </>
  )
}

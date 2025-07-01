import { Button } from "@/components/ui/button";
import { Card, CardAction, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { Separator } from "@/components/ui/separator";
import UpcomingBookings from "@/components/tables/upcoming-bookings";
import UserGreeting from "@/components/user-greeting";
import { List, SquarePlus } from "lucide-react";
import { Link } from "react-router";

// Admin Home Page
export default function AdminHomePage() {
  return (
    <>
      <UserGreeting />
      <Separator orientation="horizontal" />
      <Card>
        <CardHeader>
          <CardTitle>Pending Booking Requests</CardTitle>
          <CardAction>
            <div className="flex gap-2">
              <Button variant="outline" size="sm" asChild className="max-sm:hidden">
                <Link to="/student/bookings">
                  <List /> All Bookings
                </Link>
              </Button>
              <Button size="sm" asChild>
                <Link to="/student/bookings/new">
                  <SquarePlus /> New Blockout
                </Link>
              </Button>
            </div>
          </CardAction>
        </CardHeader>
        <CardContent>
          {/* TODO: Change this to the actual pending bookings table */}
          <UpcomingBookings />
        </CardContent>
      </Card>
    </>
  )
}

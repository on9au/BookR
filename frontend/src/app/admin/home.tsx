import { Button } from "@/components/ui/button";
import { Card, CardAction, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { Separator } from "@/components/ui/separator";
import UserGreeting from "@/components/user-greeting";
import { List, SquarePlus } from "lucide-react";
import { Link } from "react-router";
import PendingBookings from "@/components/tables/admin/pending-bookings";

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
                <Link to="/admin/bookings">
                  <List /> All Bookings
                </Link>
              </Button>
              <Button size="sm" asChild>
                <Link to="/admin/bookings/new-blockout">
                  <SquarePlus /> New Blockout
                </Link>
              </Button>
            </div>
          </CardAction>
        </CardHeader>
        <CardContent>
          <PendingBookings />
        </CardContent>
      </Card>
    </>
  )
}

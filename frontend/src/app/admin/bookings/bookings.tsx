import AllBookings from "@/components/tables/admin/all-bookings"
import { Button } from "@/components/ui/button"
import { Card, CardAction, CardContent, CardHeader, CardTitle } from "@/components/ui/card"
import { SquarePlus } from "lucide-react"
import { Link } from "react-router"

// Admin My Booking Page
export default function AdminBookingsPage() {
  return (
    <Card>
      <CardHeader>
        <CardTitle>All Bookings</CardTitle>
        <CardAction>
          <Button size="sm" asChild>
            <Link to="/admin/bookings/new-blockout">
              <SquarePlus /> New Blockout
            </Link>
          </Button>
        </CardAction>
      </CardHeader>
      <CardContent>
        <AllBookings />
      </CardContent>
    </Card>
  )
}

import BookingHistory from "@/components/tables/student/booking-history"
import { Button } from "@/components/ui/button"
import { Card, CardAction, CardContent, CardHeader, CardTitle } from "@/components/ui/card"
import { Plus } from "lucide-react"
import { Link } from "react-router"

// Student My Booking Page
export default function StudentBookingsPage() {
  return (
    <Card>
      <CardHeader>
        <CardTitle>My Bookings</CardTitle>
        <CardAction>
          <Button size="sm" asChild>
            <Link to="/student/bookings/new">
              <Plus /> New Booking
            </Link>
          </Button>
        </CardAction>
      </CardHeader>
      <CardContent>
        <BookingHistory />
      </CardContent>
    </Card>
  )
}

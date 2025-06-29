import BookingHistory from "@/components/tables/booking-history"
import { Outlet, useMatch } from "react-router"

// Student My Booking Page
export default function BookingsPage() {
  const match = useMatch("/student/bookings/:bookingId")

  if (match) {
    return <Outlet /> // Show only nested booking page
  }

  return (
    <BookingHistory />
  )
}

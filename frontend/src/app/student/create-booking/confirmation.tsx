import { Button } from "@/components/ui/button";
import { Card, CardContent } from "@/components/ui/card";
import type { components } from "@/types/api";
import { CircleCheckBig, FileText, Home } from "lucide-react";
import { Link, Navigate, useLocation } from "react-router";

type ApiBookingDetailedStudent = components["schemas"]["BookingDetailedStudent"];

// Completed booking confirmation page
export default function BookingConfirmation() {
  const location = useLocation();
  const completeBooking = location.state?.complete_booking as ApiBookingDetailedStudent | undefined;

  if (!completeBooking) {
    return <Navigate to="/student/bookings" replace />
  }


  return (
    <div className="flex flex-col items-center justify-center h-full gap-4">
      <CircleCheckBig className="size-24 text-green-600" />
      <h1 className="text-2xl font-bold">Booking Request Sent!</h1>
      <Card className="w-fit text-sm">
        <CardContent className="px-4 py-2">
          <div className="flex justify-between gap-6">
            <div className="flex flex-col">
              <span className="text-muted-foreground">Date:</span>
              <span className="font-medium">{new Date(completeBooking.date).toLocaleDateString("en-AU")}</span>
            </div>
            <div className="flex flex-col">
              <span className="text-muted-foreground">Time:</span>
              <span className="font-medium">{completeBooking.time?.name}</span>
            </div>
            <div className="flex flex-col">
              <span className="text-muted-foreground">Room:</span>
              <span className="font-medium">{completeBooking.room?.name}</span>
            </div>
          </div>
        </CardContent>
      </Card>
      <div className="flex gap-2">
        <Button variant="default" asChild>
          <Link to={`/student/bookings/${completeBooking.id}`}>
            <FileText />
            View Booking Details
          </Link>
        </Button>
        <Button variant="secondary" asChild>
          <Link to="/student/home">
            <Home />
            Return Home
          </Link>
        </Button>
      </div>
    </div>
  )
}

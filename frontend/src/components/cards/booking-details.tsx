import type { components } from "@/types/api";
import { Card, CardContent, CardHeader, CardTitle } from "../ui/card";

type ApiStudentBooking = components["schemas"]["BookingDetailedStudent"];

// Booking Details Card
// Contains user-provided details for the booking
export default function BookingDetailsCard({
  booking,
}: { booking: ApiStudentBooking }) {
  return (
    <Card>
      <CardHeader>
        <CardTitle>
          Booking Notes
        </CardTitle>
      </CardHeader>
      <CardContent className="flex flex-col gap-6">
        {booking.details.type === "AdminBlockout" ? (
          <>
            <div>
              <div className="text-muted-foreground">Blockout Reason:</div>
              <div className="font-medium">
                {booking.details.data.reason}
              </div>
            </div>
          </>
        ) : booking.details.type === "Student" ? (
          <>
            <div>
              <div className="text-muted-foreground">Purpose:</div>
              <div className="font-medium">
                {booking.details.data.purpose}
              </div>
            </div>

            <div>
              <div className="text-muted-foreground">Attendees:</div>
              <div className="font-medium">
                {booking.details.data.attendees}
              </div>
            </div>

            <div>
              <div className="text-muted-foreground">Requirements:</div>
              <div className="font-medium">
                {booking.details.data.requirements}
              </div>
            </div>
          </>
        ) : (
          <div className="text-muted-foreground">
            Unknown booking type.
          </div>
        )}
      </CardContent>
    </Card>
  )
}

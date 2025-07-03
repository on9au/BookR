import type { components } from "@/types/api";
import { Card, CardContent, CardHeader, CardTitle } from "../ui/card";
import BookingStatusBadge from "../booking-status-badge";

type ApiBookingDetailedAdmin = components["schemas"]["BookingDetailedAdmin"];
type ApiBookingDetailedStudent = components["schemas"]["BookingDetailedStudent"];
type ApiBookingDetailed = ApiBookingDetailedAdmin | ApiBookingDetailedStudent;

// Booking Metadata Card
// Contains booking date, time, room, and status
export default function BookingMetaCard({
  booking,
  showId = false,
  showUser = false,
  showCreatedUpdated = false,
}: {
  booking: ApiBookingDetailed
  showId?: boolean
  showUser?: boolean
  showCreatedUpdated?: boolean
}) {
  return (
    <Card>
      <CardHeader>
        <CardTitle>
          Booking Metadata
        </CardTitle>
      </CardHeader>
      <CardContent className="flex flex-col gap-6">
        {showId && (
          <div>
            <div className="text-muted-foreground">ID:</div>
            <div className="font-medium">
              {booking.id}
            </div>
          </div>
        )}

        {showUser && (
          <div>
            <div className="text-muted-foreground">User:</div>
            <div className="font-medium">
              {(booking as ApiBookingDetailedAdmin).user?.name || "Unknown User"}
            </div>
          </div>
        )}

        <div>
          <div className="text-muted-foreground">Date:</div>
          <div className="font-medium">
            {new Date(booking.date).toLocaleDateString("en-AU")}
          </div>
        </div>

        <div>
          <div className="text-muted-foreground">Time:</div>
          <div className="font-medium">{booking.time?.name ?? "Unknown Time Slot"}</div>
        </div>

        <div>
          <div className="text-muted-foreground">Room:</div>
          <div className="font-medium">{booking.room?.name ?? "Unknown Room"}</div>
        </div>

        <div>
          <div className="text-muted-foreground">Status:</div>
          <div className="font-medium">
            <BookingStatusBadge status={booking.status} />
          </div>
        </div>

        {showCreatedUpdated && (
          <>
            <div>
              <div className="text-muted-foreground">Created at:</div>
              <div className="font-medium">
                {new Date((booking as ApiBookingDetailedAdmin).created_at || "").toLocaleString("en-AU")}
              </div>
            </div>

            <div>
              <div className="text-muted-foreground">Updated at:</div>
              <div className="font-medium">
                {new Date((booking as ApiBookingDetailedAdmin).updated_at || "").toLocaleString("en-AU")}
              </div>
            </div>
          </>
        )}
      </CardContent>
    </Card>
  )
}

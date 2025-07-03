import { BookingButtonsStudent } from "@/components/booking-buttons";
import BookingDetailsCard from "@/components/cards/booking-details";
import BookingMetaCard from "@/components/cards/booking-meta";
import { useCancelBooking } from "@/hooks/use-booking";
import { $api } from "@/lib/api";
import { useParams } from "react-router";
import { toast } from "sonner";

// Student Detailed Booking page
export default function StudentBookingIdPage() {
  const { bookingId } = useParams();

  const cancelBooking = useCancelBooking();

  if (!bookingId || isNaN(parseInt(bookingId))) {
    return <div>Invalid bookingId.</div>
  }

  const { data, error, isLoading } = $api.useQuery(
    "get",
    "/bookings/{booking_id}",
    {
      params: {
        path: {
          booking_id: parseInt(bookingId),
        }
      },
    }
  )

  if (error) {
    console.error("Error fetching booking:", error);
    toast.error(error?.error ?? "An unexpected error occurred. Please try again later.");
    return <div className="text-red-500">Error loading booking: {error.error || "An unexpected error occurred."}</div>
  }

  if (!data || isLoading) {
    return <div>Loading...</div>
  }

  const onCancelBooking = () => {
    cancelBooking.mutate({
      params: {
        path: {
          booking_id: parseInt(bookingId),
        }
      }
    })
  }

  return (
    <>
      <BookingMetaCard booking={data} />
      <BookingDetailsCard booking={data} />
      <BookingButtonsStudent booking={data} onCancelBooking={onCancelBooking} />
    </>
  )
}

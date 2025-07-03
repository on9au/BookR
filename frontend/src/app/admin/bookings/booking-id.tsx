import { BookingButtonsAdmin } from "@/components/booking-buttons";
import BookingDetailsCard from "@/components/cards/booking-details";
import BookingMetaCard from "@/components/cards/booking-meta";
import { useApproveBooking, useForceCancelBooking, useRejectBooking } from "@/hooks/use-booking";
import { $api } from "@/lib/api";
import { useParams } from "react-router";
import { toast } from "sonner";

// Admin Detailed Booking page
export default function AdminBookingIdPage() {
  const { bookingId } = useParams();

  const cancelBooking = useForceCancelBooking();
  const approveBooking = useApproveBooking();
  const rejectBooking = useRejectBooking();

  if (!bookingId || isNaN(parseInt(bookingId))) {
    return <div>Invalid bookingId.</div>
  }

  const { data, error, isLoading } = $api.useQuery(
    "get",
    "/admin/bookings/{booking_id}",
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

  const onApproveBooking = () => {
    approveBooking.mutate({
      params: {
        path: {
          booking_id: parseInt(bookingId),
        }
      }
    })
  }

  const onRejectBooking = () => {
    rejectBooking.mutate({
      params: {
        path: {
          booking_id: parseInt(bookingId),
        }
      }
    })
  }

  return (
    <>
      <BookingMetaCard
        booking={data}
        showId={true}
        showUser={true}
        showCreatedUpdated={true}
      />
      <BookingDetailsCard booking={data} />
      <BookingButtonsAdmin
        booking={data}
        onCancelBooking={onCancelBooking}
        onApproveBooking={onApproveBooking}
        onRejectBooking={onRejectBooking}
      />
    </>
  )
}

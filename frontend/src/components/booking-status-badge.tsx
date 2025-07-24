import type { components } from "@/types/api";
import { Check, CircleQuestionMark, Loader, Minus, Square, X } from "lucide-react";
import { Badge } from "./ui/badge";

type ApiBookingStatus = components["schemas"]["BookingStatus"];

// Booking Status Badge Component
// renders a badge depending on the booking status
export default function BookingStatusBadge({ status }: { status: ApiBookingStatus }) {
  switch (status) {
    case "pending":
      return (
        <Badge
          variant="secondary"
          className="bg-yellow-300 text-black"
        >
          <Loader />
          Pending
        </Badge>
      )
    case "approved":
      return (
        <Badge
          variant="secondary"
          className="bg-green-300 text-black"
        >
          <Check />
          Approved
        </Badge>
      )
    case "rejected":
      return (
        <Badge
          variant="secondary"
          className="bg-red-300 text-black"
        >
          <X />
          Rejected
        </Badge>
      )
    case "cancelled":
      return (
        <Badge
          variant="secondary"
          className="bg-gray-300 text-black"
        >
          <Minus />
          Cancelled
        </Badge>
      )
    case "adminBlockout":
      return (
        <Badge
          variant="secondary"
          className="bg-black text-white"
        >
          <Square />
          Admin Blockout
        </Badge>
      )
    default:
      return (
        <Badge
          variant="secondary"
          className="bg-gray-800 text-white"
        >
          <CircleQuestionMark />
          Unknown
        </Badge>
      )
  }
}

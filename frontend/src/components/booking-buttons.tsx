import type { components } from "@/types/api";
import { Button } from "./ui/button";
import { Check, X } from "lucide-react";
import { AlertDialog, AlertDialogAction, AlertDialogCancel, AlertDialogContent, AlertDialogDescription, AlertDialogFooter, AlertDialogHeader, AlertDialogTitle } from "./ui/alert-dialog";
import { useState } from "react";

type ApiStudentBooking = components["schemas"]["BookingDetailedStudent"];

// Booking action buttons dependent on booking status
// Student view
export function BookingButtonsStudent({
  booking,
  onCancelBooking,
}: {
  booking: ApiStudentBooking;
  onCancelBooking?: () => void;
}) {
  const [showCancelAlert, setShowCancelAlert] = useState(false);

  if (booking.status === "pending" || booking.status === "approved") {
    return (
      <>
        <Button variant="destructive" onClick={() => setShowCancelAlert(true)}>
          <X />
          Cancel Booking
        </Button>
        <AlertDialog open={showCancelAlert} onOpenChange={setShowCancelAlert}>
          <AlertDialogContent>
            <AlertDialogHeader>
              <AlertDialogTitle>Are you sure?</AlertDialogTitle>
              <AlertDialogDescription>
                This will cancel your booking and cannot be undone.
              </AlertDialogDescription>
            </AlertDialogHeader>
            <AlertDialogFooter>
              <AlertDialogCancel onClick={() => setShowCancelAlert(false)}>
                Back
              </AlertDialogCancel>
              <AlertDialogAction onClick={onCancelBooking}>
                Cancel Booking
              </AlertDialogAction>
            </AlertDialogFooter>
          </AlertDialogContent>
        </AlertDialog>
      </>

    );
  }

  return null; // No actions available for other statuses
}


// Booking action buttons dependent on booking status
// Admin view
export function BookingButtonsAdmin({
  booking,
  onCancelBooking,
  onApproveBooking,
  onRejectBooking,
}: {
  booking: ApiStudentBooking;
  onCancelBooking?: () => void;
  onApproveBooking?: () => void;
  onRejectBooking?: () => void;
}) {
  const [showDeleteAlert, setShowDeleteAlert] = useState(false);

  if (booking.status === "approved") {
    return (
      <>
        <Button variant="destructive" onClick={onCancelBooking}>
          <X />
          Cancel Booking
        </Button>
      </>
    );
  }

  if (booking.status === "pending") {
    return (
      <div className="flex gap-2 justify-center">
        <Button
          variant="destructive"
          className="flex-1"
          onClick={onRejectBooking}
        >
          <X />
          Reject Booking
        </Button>
        <Button
          variant="secondary"
          className="flex-1 bg-green-500 hover:bg-green-400 text-white"
          onClick={onApproveBooking}
        >
          <Check />
          Approve Booking
        </Button>      </div>
    );
  }

  if (booking.status === "adminBlockout") {
    return (
      <>
        <Button variant="destructive" onClick={() => setShowDeleteAlert(true)}>
          <X />
          Cancel Blockout
        </Button>
        <AlertDialog open={showDeleteAlert} onOpenChange={setShowDeleteAlert}>
          <AlertDialogContent>
            <AlertDialogHeader>
              <AlertDialogTitle>Are you sure?</AlertDialogTitle>
              <AlertDialogDescription>
                This will permanently cancel the blockout and cannot be undone.
              </AlertDialogDescription>
            </AlertDialogHeader>
            <AlertDialogFooter>
              <AlertDialogCancel onClick={() => setShowDeleteAlert(false)}>
                Back
              </AlertDialogCancel>
              <AlertDialogAction onClick={onCancelBooking}>
                Cancel Blockout
              </AlertDialogAction>
            </AlertDialogFooter>
          </AlertDialogContent>
        </AlertDialog>
      </>
    );
  }

  return null; // No actions available for other statuses
}

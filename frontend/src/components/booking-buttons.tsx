import type { components } from "@/types/api";
import { Button } from "./ui/button";
import { Check, Trash, X } from "lucide-react";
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

  if (booking.status === "Pending" || booking.status === "Approved") {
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

  if (booking.status === "Approved") {
    return (
      <>
        <Button variant="destructive" onClick={onCancelBooking}>
          <X />
          Cancel Booking
        </Button>
      </>
    );
  }

  if (booking.status === "Pending") {
    return (
      <div className="flex gap-2">
        <Button variant="destructive" onClick={onRejectBooking}>
          <X />
          Reject Booking
        </Button>
        <Button variant="secondary" className="bg-green-500 text-white" onClick={onApproveBooking}>
          <Check />
          Approve Booking
        </Button>
      </div>
    );
  }

  if (booking.status === "AdminBlockout") {
    return (
      <>
        <Button variant="destructive" onClick={() => setShowDeleteAlert(true)}>
          <Trash />
          Delete Blockout
        </Button>
        <AlertDialog open={showDeleteAlert} onOpenChange={setShowDeleteAlert}>
          <AlertDialogContent>
            <AlertDialogHeader>
              <AlertDialogTitle>Are you sure?</AlertDialogTitle>
              <AlertDialogDescription>
                This will permanently delete the blockout and cannot be undone.
              </AlertDialogDescription>
            </AlertDialogHeader>
            <AlertDialogFooter>
              <AlertDialogCancel onClick={() => setShowDeleteAlert(false)}>
                Back
              </AlertDialogCancel>
              <AlertDialogAction onClick={onCancelBooking}>
                Delete Blockout
              </AlertDialogAction>
            </AlertDialogFooter>
          </AlertDialogContent>
        </AlertDialog>
      </>
    );
  }

  return null; // No actions available for other statuses
}

import {
  AlertDialog,
  AlertDialogContent,
  AlertDialogHeader,
  AlertDialogFooter,
  AlertDialogTitle,
  AlertDialogCancel,
  AlertDialogAction,
  AlertDialogDescription,
} from "@/components/ui/alert-dialog";
import type { components } from "@/types/api";
import BookingStatusBadge from "../booking-status-badge";
import { Card, CardContent } from "../ui/card";

type ApiBookingAdmin = components["schemas"]["BookingAdmin"];

interface ConflictWarningDialogProps {
  open: boolean;
  setOpen: (v: boolean) => void;
  conflicts: ApiBookingAdmin[];
  onConfirm: () => void;
}

// Dialog to warn about potential booking conflicts
export function ConflictWarningDialog({
  open,
  setOpen,
  conflicts,
  onConfirm,
}: ConflictWarningDialogProps) {
  return (
    <AlertDialog open={open} onOpenChange={setOpen}>
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle>Potential Booking Conflicts</AlertDialogTitle>
          <AlertDialogDescription>
            If you proceed, the following bookings will be cancelled or rejected:
          </AlertDialogDescription>
        </AlertDialogHeader>
        <div className="space-y-2 max-h-[300px] overflow-auto text-sm">
          {conflicts.map((conflict) => (
            <Card
              key={conflict.id}
              className="cursor-pointer hover:bg-muted transition"
              onClick={() => window.open(`/admin/bookings/${conflict.id}`, "_blank")}
            >
              <CardContent>
                <div>ID: {conflict.id}</div>
                <div>User: {conflict.user_id}</div>
                <div>{conflict.date} @ {conflict.time_slot_name}</div>
                <div>Room: {conflict.room_name}</div>
                <BookingStatusBadge status={conflict.status} />
              </CardContent>
            </Card>
          ))}
        </div>
        <AlertDialogFooter>
          <AlertDialogCancel>Cancel</AlertDialogCancel>
          <AlertDialogAction onClick={onConfirm}>Create Anyway</AlertDialogAction>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  );
}

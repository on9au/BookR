import { $api } from "@/lib/api";
import { toast } from "sonner";
import TableSkeleton from "./table-skeleton";
import { DataTable } from "../ui/data-table";
import { booking_student_columns } from "@/types/columns";

// Student all bookings table component
// Contains pagination and sorting controls
// TODO: actually implement pagination and sorting
export default function BookingHistory() {
  const { data, error, isLoading } = $api.useQuery(
    "get",
    "/bookings",
  )

  // Toast on error
  if (error) {
    console.error("Error fetching bookings:", error);

    toast.error(error?.error ?? "An unexpected error occurred. Please try again later.");
  }

  return (
    <>
      {isLoading || !data ? (
        <TableSkeleton
          rows={5}
          headers={["Date", "Time", "Room", "Status", "Actions"]}
        />
      ) : error ? (
        <div className="text-red-500 text-center">
          Error loading bookings: {error?.error || "An unexpected error occurred."}
        </div>
      ) : (
        // <Table className="w-full mx-auto">
        //   <TableHeader>
        //     <TableRow>
        //       <TableHead>Date</TableHead>
        //       <TableHead>Time</TableHead>
        //       <TableHead>Room</TableHead>
        //       <TableHead>Status</TableHead>
        //       <TableHead>Actions</TableHead>
        //     </TableRow>
        //   </TableHeader>
        //   <TableBody>
        //     {data.map((booking) => (
        //       <TableRow key={booking.id}>
        //         <TableCell>{new Date(booking.date).toLocaleDateString()}</TableCell>
        //         <TableCell>{booking.time_slot_name}</TableCell>
        //         <TableCell>{booking.room_name}</TableCell>
        //         <TableCell>{booking.status}</TableCell>
        //         <TableCell></TableCell>
        //       </TableRow>
        //     ))}
        //   </TableBody>
        // </Table>
        <DataTable columns={booking_student_columns} data={data} />
      )}
    </>
  )
}

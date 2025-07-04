import { $api } from "@/lib/api";
import { toast } from "sonner";
import TableSkeleton from "../table-skeleton";
import { DataTableSorted } from "@/components/ui/data-table-sorted";
import NoRoomsAdmin from "./no-rooms";
import { useChangeTimeSlotBookable, useDeleteTimeSlot } from "@/hooks/use-time-slot";
import { timeSlotAdminColumns } from "@/types/columns/time-slots-admin";

// Admin all time slots table component
// Contains pagination and sorting controls
// TODO: actually implement pagination and sorting
export default function AllTimeSlots() {
  const deleteTimeSlot = useDeleteTimeSlot();
  const changeTimeSlotBookable = useChangeTimeSlotBookable();
  const { data, error, isLoading } = $api.useQuery(
    "get",
    "/admin/time-slots",
  )

  const onDeleteTimeSlots = (timeId: number) => {
    deleteTimeSlot.mutate({
      params: {
        path: {
          id: timeId,
        }
      }
    })
  }

  const onChangeStudentBookable = (timeId: number, bookable: boolean) => {
    changeTimeSlotBookable.mutate({
      params: {
        path: {
          id: timeId,
        }
      },
      body: {
        student_bookable: bookable
      }
    })
  }

  // Toast on error
  if (error) {
    console.error("Error fetching time slots:", error);

    toast.error(error?.error ?? "An unexpected error occurred. Please try again later.");
  }

  return (
    <>
      {isLoading || !data ? (
        <TableSkeleton
          rows={5}
          headers={["ID", "Name", "Created At", "Actions"]}
        />
      ) : error ? (
        <div className="text-red-500 text-center">
          Error loading time slots: {error?.error || "An unexpected error occurred."}
        </div>
      ) : (
        <DataTableSorted columns={timeSlotAdminColumns(onDeleteTimeSlots, onChangeStudentBookable)} data={data} noResults={NoRoomsAdmin()} />
      )
      }
    </>
  )
}

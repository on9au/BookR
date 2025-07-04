import { $api } from "@/lib/api";
import { toast } from "sonner";
import TableSkeleton from "../table-skeleton";
import { DataTableSorted } from "@/components/ui/data-table-sorted";
import NoRoomsAdmin from "./no-rooms";
import { roomAdminColumns } from "@/types/columns/rooms-admin";
import { useDeleteRoom } from "@/hooks/use-room";

// Admin all rooms table component
// Contains pagination and sorting controls
// TODO: actually implement pagination and sorting
export default function AllRooms() {
  const deleteRoom = useDeleteRoom();
  const { data, error, isLoading } = $api.useQuery(
    "get",
    "/admin/rooms",
  )

  const onDeleteRoom = (roomId: number) => {
    deleteRoom.mutate({
      params: {
        path: {
          id: roomId,
        }
      }
    })
  }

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
          headers={["ID", "Name", "Created At", "Actions"]}
        />
      ) : error ? (
        <div className="text-red-500 text-center">
          Error loading rooms: {error?.error || "An unexpected error occurred."}
        </div>
      ) : (
        <DataTableSorted columns={roomAdminColumns(onDeleteRoom)} data={data} noResults={NoRoomsAdmin()} />
      )}
    </>
  )
}

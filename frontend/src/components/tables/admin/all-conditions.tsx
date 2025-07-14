import { $api } from "@/lib/api";
import { toast } from "sonner";
import TableSkeleton from "../table-skeleton";
import { DataTableSorted } from "@/components/ui/data-table-sorted";
import { useDeleteCondition, useMoveConditionDown, useMoveConditionUp } from "@/hooks/use-condition";
import { conditionAdminColumns } from "@/types/columns/conditions-admin";
import NoConditionsAdmin from "./no-conditions";

// Admin all conditions table component
// Contains pagination and sorting controls
// TODO: actually implement pagination and sorting
export default function AllConditions() {
  const deleteCondition = useDeleteCondition();
  const moveConditionUp = useMoveConditionUp();
  const moveConditionDown = useMoveConditionDown();
  const { data, error, isLoading } = $api.useQuery(
    "get",
    "/admin/conditions",
  )

  const onDeleteCondition = (conditionId: number) => {
    deleteCondition.mutate({
      params: {
        path: {
          id: conditionId,
        }
      }
    })
  }

  const onMoveConditionUp = (conditionId: number) => {
    moveConditionUp.mutate({
      params: {
        path: {
          id: conditionId,
        }
      }
    })
  }

  const onMoveConditionDown = (conditionId: number) => {
    moveConditionDown.mutate({
      params: {
        path: {
          id: conditionId,
        }
      }
    })
  }

  // Toast on error
  if (error) {
    console.error("Error fetching conditions:", error);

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
        <DataTableSorted columns={conditionAdminColumns(onDeleteCondition, onMoveConditionUp, onMoveConditionDown)} data={data} noResults={NoConditionsAdmin()} />
      )}
    </>
  )
}

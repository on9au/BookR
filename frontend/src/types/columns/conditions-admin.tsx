import type { ColumnDef } from "@tanstack/react-table"
import type { components } from "../api"
import { Button } from "@/components/ui/button"
import { MoreHorizontal } from "lucide-react"
import { DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger } from "@/components/ui/dropdown-menu"

export function conditionAdminColumns(
  onDeleteCondition: (conditionId: number) => void,
  onMoveConditionUp: (conditionId: number) => void,
  onMoveConditionDown: (conditionId: number) => void
): ColumnDef<components["schemas"]["ConditionAdmin"]>[] {
  return [
    {
      accessorKey: "description",
      header: "Description",
    },
    {
      id: "actions",
      cell: ({ row }) => {
        const condition = row.original

        return (
          <>
            <DropdownMenu>
              <DropdownMenuTrigger asChild>
                <Button variant="ghost" className="h-8 w-8 p-0">
                  <span className="sr-only">Open menu</span>
                  <MoreHorizontal className="h-4 w-4" />
                </Button>
              </DropdownMenuTrigger>
              <DropdownMenuContent align="end">
                <DropdownMenuItem variant="destructive" onClick={(e) => {
                  e.preventDefault();
                  onDeleteCondition(condition.id);
                }}>
                  Delete Condition
                </DropdownMenuItem>
              </DropdownMenuContent>
            </DropdownMenu>
          </>
        )
      },
    },
  ]
}

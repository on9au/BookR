import { Button } from "@/components/ui/button";
import { DataTableColumnHeader } from "@/components/ui/data-table-column-header";
import { DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger } from "@/components/ui/dropdown-menu";
import type { components } from "@/types/api";
import type { ColumnDef } from "@tanstack/react-table";
import { MoreHorizontal } from "lucide-react";



export function roomAdminColumns(
  onDeleteRoom: (roomId: number) => void
): ColumnDef<components["schemas"]["RoomAdmin"]>[] {
  return [
    {
      accessorKey: "id",
      header: ({ column }) => {
        return (
          <DataTableColumnHeader column={column} title="ID" />
        )
      },
    },
    {
      accessorKey: "name",
      header: ({ column }) => {
        return (
          <DataTableColumnHeader column={column} title="Name" />
        )
      },
    },
    {
      accessorKey: "created_at",
      cell: ({ row }) => new Date(row.getValue("created_at")).toLocaleDateString(),
      header: ({ column }) => {
        return (
          <DataTableColumnHeader column={column} title="Created At" />
        )
      },
    },
    {
      id: "actions",
      cell: ({ row }) => {
        const room = row.original;
        return (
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
                onDeleteRoom(room.id);
              }}>
                Delete Room
              </DropdownMenuItem>
            </DropdownMenuContent>
          </DropdownMenu>
        );
      }
    }
  ]
}

import AllRooms from "@/components/tables/admin/all-rooms"
import { Button } from "@/components/ui/button"
import { Card, CardAction, CardContent, CardHeader, CardTitle } from "@/components/ui/card"
import { Dialog, DialogClose, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle, DialogTrigger } from "@/components/ui/dialog"
import { Input } from "@/components/ui/input"
import { useCreateRoom } from "@/hooks/use-room"
import { Label } from "@radix-ui/react-label"
import { Plus } from "lucide-react"
import { useEffect, useState } from "react"
import { toast } from "sonner"

// New Room Dialog
function NewRoomDialog() {
  const [name, setName] = useState<string>("");
  const [open, setOpen] = useState<boolean>(false);

  const createRoom = useCreateRoom();


  const onSubmit = (e: React.FormEvent) => {
    e.preventDefault();
    if (!name.trim()) {
      toast.warning("Room name cannot be empty");
      return;
    }

    createRoom.mutate({
      body: {
        name
      }
    });
  };

  useEffect(() => {
    if (createRoom.isSuccess) {
      setOpen(false);
    }
  }, [createRoom.isSuccess]);

  return (
    <Dialog open={open} onOpenChange={setOpen} defaultOpen={false}>
      <DialogTrigger asChild>
        <Button size="sm">
          <Plus /> New Room
        </Button>
      </DialogTrigger>
      <DialogContent className="sm:max-w-[425px]">
        <DialogHeader>
          <DialogTitle>Create Room</DialogTitle>
          <DialogDescription>
            Create a new room here. Click create when you&apos;re
            done.
          </DialogDescription>
        </DialogHeader>
        <div className="grid gap-4">
          <div className="grid gap-3">
            <Label htmlFor="name">Room Name</Label>
            <Input
              id="name"
              name="name"
              value={name}
              onChange={(e) => setName(e.target.value)}
              placeholder="e.g. PA01"
            />
          </div>
        </div>
        <DialogFooter>
          <DialogClose asChild>
            <Button variant="outline">Cancel</Button>
          </DialogClose>
          <Button type="submit" disabled={createRoom.isPending} onClick={onSubmit}>
            {createRoom.isPending ? "Creating..." : "Create Room"}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog >
  )
}

// Admin Room Management Page
export default function AdminRoomsPage() {
  return (
    <Card>
      <CardHeader>
        <CardTitle>All Rooms</CardTitle>
        <CardAction>
          <NewRoomDialog />
        </CardAction>
      </CardHeader>
      <CardContent>
        <AllRooms />
      </CardContent>
    </Card>
  )
}

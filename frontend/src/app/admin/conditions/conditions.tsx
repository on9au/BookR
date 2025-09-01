import AllConditions from "@/components/tables/admin/all-conditions"
import { Button } from "@/components/ui/button"
import { Card, CardAction, CardContent, CardHeader, CardTitle } from "@/components/ui/card"
import { Dialog, DialogClose, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle, DialogTrigger } from "@/components/ui/dialog"
import { Input } from "@/components/ui/input"
import { useCreateCondition } from "@/hooks/use-condition"
import { Label } from "@radix-ui/react-label"
import { Plus } from "lucide-react"
import { useEffect, useState } from "react"
import { toast } from "sonner"

// New Condition Dialog
function NewConditionDialog() {
  const [description, setDescription] = useState<string>("");
  const [open, setOpen] = useState<boolean>(false);

  const createCondition = useCreateCondition();

  const onSubmit = (e: React.FormEvent) => {
    e.preventDefault();
    if (!description.trim()) {
      toast.warning("Condition description cannot be empty");
      return;
    }

    createCondition.mutate({
      body: {
        description: description
      }
    });
  };

  useEffect(() => {
    if (createCondition.isSuccess) {
      setOpen(false);
    }
  }, [createCondition.isSuccess]);

  return (
    <Dialog open={open} onOpenChange={setOpen} defaultOpen={false}>
      <DialogTrigger asChild>
        <Button size="sm">
          <Plus /> New Condition
        </Button>
      </DialogTrigger>
      <DialogContent className="sm:max-w-[425px]">
        <DialogHeader>
          <DialogTitle>Create Condition</DialogTitle>
          <DialogDescription>
            Create a new condition here. Click create when you&apos;re
            done.
          </DialogDescription>
        </DialogHeader>
        <div className="grid gap-4">
          <div className="grid gap-3">
            <Label htmlFor="description">Condition Description</Label>
            <Input
              id="description"
              name="description"
              value={description}
              onChange={(e) => setDescription(e.target.value)}
            />
          </div>
        </div>
        <DialogFooter>
          <DialogClose asChild>
            <Button variant="outline">Cancel</Button>
          </DialogClose>
          <Button type="submit" disabled={createCondition.isPending} onClick={onSubmit}>
            {createCondition.isPending ? "Creating..." : "Create Condition"}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog >
  )
}

// Admin Conditions Management Page
export default function AdminConditionsPage() {
  return (
    <Card>
      <CardHeader>
        <CardTitle>All Conditions</CardTitle>
        <CardAction>
          <NewConditionDialog />
        </CardAction>
      </CardHeader>
      <CardContent>
        <AllConditions />
      </CardContent>
    </Card>
  )
}

import { Button } from "@/components/ui/button";
import { LoaderCircle, SquarePlus } from "lucide-react";

// Props for the CreateBlockoutButton component
interface Props {
  disabled: boolean;
  isPending: boolean;
}

// Button to create a blockout
export function CreateBlockoutButton({ disabled, isPending }: Props) {
  return (
    <Button disabled={disabled} type="submit" className="cursor-pointer">
      {isPending ? <LoaderCircle className="h-4 w-4 animate-spin" /> : <SquarePlus />}
      {isPending ? "Creating Blockout..." : "Create Blockout"}
    </Button>
  );
}

import { Card, CardHeader, CardTitle, CardContent } from "@/components/ui/card";
import { Label } from "@/components/ui/label";
import { Textarea } from "@/components/ui/textarea";

// Props for the BlockoutReasonSection component
interface Props {
  reason: string;
  setReason: (r: string) => void;
}

// Section for providing a reason for blockout
export function BlockoutReasonSection({ reason, setReason }: Props) {
  return (
    <Card>
      <CardHeader>
        <CardTitle>Provide a Reason</CardTitle>
      </CardHeader>
      <CardContent>
        <div className="flex flex-col gap-4 max-w-lg">
          <div className="flex flex-col gap-3">
            <Label className="px-1">Reason</Label>
            <div className="relative">
              <Textarea
                value={reason}
                onChange={(e) => setReason(e.target.value)}
                placeholder="State your reason here"
                className="mt-1"
                required
              />
            </div>
          </div>
        </div>
      </CardContent>
    </Card>
  );
}

import { Card, CardContent, CardDescription, CardFooter, CardHeader, CardTitle } from "@/components/ui/card"
import { Textarea } from "@/components/ui/textarea"
import { Check, LoaderCircle } from "lucide-react"
import { Button } from "../ui/button"
import { Checkbox } from "../ui/checkbox"
import { Label } from "../ui/label"
import { $api } from "@/lib/api"

// Booking Details Form component 
export default function BookingDetailsForm({
  purpose,
  attendees,
  requirements,
  agreeConditions,
  loading,
  setPurpose: onPurposeChange,
  setAttendees: onAttendeesChange,
  setRequirements: onRequirementsChange,
  setAgreeConditions: onAgreeConditionsChange,
  onSubmit,
}: {
  purpose: string
  attendees: string
  requirements: string
  agreeConditions: boolean
  loading: boolean
  setPurpose: (value: string) => void
  setAttendees: (value: string) => void
  setRequirements: (value: string) => void
  setAgreeConditions: (value: boolean) => void
  onSubmit: (e: React.FormEvent<HTMLFormElement>) => Promise<void>;
}) {
  const conditions = $api.useQuery(
    "get",
    "/conditions"
  );

  return (
    <form onSubmit={onSubmit} className="flex flex-col gap-4">
      <Card>
        <CardHeader>
          <CardTitle>Please fill out the form below</CardTitle>
        </CardHeader>
        <CardContent className="flex flex-col gap-6">
          <div>
            <label className="font-medium flex items-center gap-1">
              Purpose <span className="text-red-500">*</span>
            </label>
            <Textarea
              value={purpose}
              onChange={(e) => onPurposeChange(e.target.value)}
              placeholder="Enter your purpose here"
              className="mt-1"
              required
            />
            <p className="text-sm text-muted-foreground mt-1">
              The reason you want to create a music room booking.
            </p>
          </div>

          <div>
            <label className="font-medium flex items-center gap-1">
              Attendees <span className="text-red-500">*</span>
            </label>
            <Textarea
              value={attendees}
              onChange={(e) => onAttendeesChange(e.target.value)}
              placeholder="List your attendees here"
              className="mt-1"
              required
            />
            <p className="text-sm text-muted-foreground mt-1">
              People who will attend this booking.
            </p>
          </div>

          <div>
            <label className="font-medium flex items-center gap-1">
              Requirements <span className="text-red-500">*</span>
            </label>
            <Textarea
              value={requirements}
              onChange={(e) => onRequirementsChange(e.target.value)}
              placeholder="List your requirements here"
              className="mt-1"
              required
            />
            <p className="text-sm text-muted-foreground mt-1">
              Resources you need which are not owned by the attendees.
            </p>
          </div>
        </CardContent>
      </Card>
      <Card>
        <CardHeader>
          <CardTitle>
            Conditions
          </CardTitle>
          <CardDescription>
            By booking this room, you agree to the following conditions:
          </CardDescription>
        </CardHeader>
        <CardContent>
          {
            conditions.isLoading ? (
              <>Loading...</>
            ) : conditions.isError ? (
              <div className="text-red-500">
                {conditions.error?.error || "An error occurred while fetching conditions."}
              </div>
            ) : conditions.data && conditions.data.length > 0 && (
              <div className="space-y-2">
                {conditions.data.map((condition) => (
                  <div key={condition.id} className="flex items-start space-x-2">
                    <Label>{condition.description}</Label>
                  </div>
                ))}
              </div>
            ) || (
              <div className="text-muted-foreground">
                No conditions available at the moment.
              </div>
            )
          }
        </CardContent>
        <CardFooter>
          <div className="flex space-x-2">
            <Checkbox required id="agree-conditions" checked={agreeConditions} onCheckedChange={(e) => {
              onAgreeConditionsChange(e === true);
            }} />
            <Label htmlFor="agree-conditions">I agree to the above conditions.</Label>
          </div>
        </CardFooter>
      </Card>
      <Button
        type="submit"
      >
        {loading && (
          <LoaderCircle className="h-4 w-4 animate-spin" />
        ) || (
            <Check />
          )}
        {loading ? "Submitting..." : "Submit Booking Request"}
      </Button>
    </form>
  )
}

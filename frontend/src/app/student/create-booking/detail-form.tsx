import TempLockDetailsCard from "@/components/cards/temp-lock-card";
import { TempLockDetailsHeader } from "@/components/cards/temp-lock-header";
import BookingDetailsForm from "@/components/create-booking/details-form";
import { useCreateBooking } from "@/hooks/use-booking";
import { $api } from "@/lib/api";
import type { components } from "@/types/api";
import { useEffect, useState } from "react";
import { useLocation, useParams } from "react-router";
import { toast } from "sonner";

type ApiTemporaryLock = components["schemas"]["TemporaryLock"];

// Input details for creating a booking after temporary lock creation
export default function DetailForm() {
  const { lockId } = useParams();
  const location = useLocation();
  const lockFromState = location.state?.lock as ApiTemporaryLock | undefined;

  const createBooking = useCreateBooking();

  const [purpose, setPurpose] = useState<string>("");
  const [attendees, setAttendees] = useState<string>("");
  const [requirements, setRequirements] = useState<string>("");
  const [agreeConditions, setAgreeConditions] = useState<boolean>(false);

  useEffect(() => {
    const handleBeforeUnload = (e: BeforeUnloadEvent) => {
      e.preventDefault()
    }

    window.addEventListener("beforeunload", handleBeforeUnload)
    return () => window.removeEventListener("beforeunload", handleBeforeUnload)
  }, [])

  if (!lockId || isNaN(parseInt(lockId))) {
    return <div>Invalid lockId.</div>
  }

  const onSubmit = async (e: React.FormEvent<HTMLFormElement>) => {
    e.preventDefault();

    createBooking.mutate({
      body: {
        lock_id: parseInt(lockId),
        details: {
          purpose,
          attendees,
          requirements,
        }
      }
    })
  }

  const shouldFetchLock = !lockFromState;

  const {
    data: lockData,
    error: lockError,
    isLoading: lockIsLoading,
  } = $api.useQuery(
    "get",
    "/temporary-locks/{id}",
    {
      params: {
        path: {
          id: parseInt(lockId) ?? 0, // Fallback to 0 if lockId is not available
        }
      }
    },
    {
      enabled: shouldFetchLock,
      cacheTime: 0,
    }
  );

  // Final source of truth for lock data
  const lock = lockFromState ?? lockData;

  if (lockError) {
    console.error("Error fetching lock data:", lockError);
    toast.error(lockError?.error ?? "An unexpected error occurred while fetching lock data.");
    return <div>Error fetching lock data. The lock might not exist, or has been expired.</div>;
  }

  if (!lock || lockIsLoading) {
    return <div>Loading...</div>;
  }

  return (
    <>
      <TempLockDetailsHeader lock={lock} />
      <TempLockDetailsCard lock={lock} />
      <BookingDetailsForm
        purpose={purpose}
        attendees={attendees}
        requirements={requirements}
        agreeConditions={agreeConditions}
        loading={createBooking.isPending}
        setPurpose={setPurpose}
        setAttendees={setAttendees}
        setRequirements={setRequirements}
        setAgreeConditions={setAgreeConditions}
        onSubmit={onSubmit}
      />
    </>
  )
}

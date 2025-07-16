import { ConflictWarningDialog } from "@/components/create-blockout/conflict-warning-dialog";
import { CreateBlockoutButton } from "@/components/create-blockout/create-button";
import { BlockoutDateTimeRoomSection } from "@/components/create-blockout/date-time-room-section";
import { BlockoutReasonSection } from "@/components/create-blockout/reason-section";
import { BlockoutRepeatSection } from "@/components/create-blockout/repeats-section";
import type { ComboBoxOption } from "@/components/ui/combo-box";
import { useCreateBlockout } from "@/hooks/use-blockout";
import { $api } from "@/lib/api";
import type { components } from "@/types/api";
import { useEffect, useMemo, useState } from "react";
import { toast } from "sonner";

type ApiTimeSlot = components["schemas"]["TimeSlotAdmin"];
type ApiRoom = components["schemas"]["RoomAdmin"];
type ApiBlockoutRepeatType = components["schemas"]["BlockoutRecurrence"]["type"];
type ApiBlockoutRecurrence = components["schemas"]["BlockoutRecurrence"];
type ApiWeekday = components["schemas"]["WeekdayDto"];
type ApiBookingAdmin = components["schemas"]["BookingAdmin"];

const allRepeatOptions: ApiBlockoutRepeatType[] = ["none", "daily", "weekly"];
const repeatTypeOptions = allRepeatOptions.map((option) => ({
  value: option,
  label: option.charAt(0).toUpperCase() + option.slice(1),
}));

const weekdays: ApiWeekday[] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];

// Admin Create Blockout page
export default function AdminCreateBlockout() {
  const [date, setDate] = useState<Date | undefined>();
  const [time, setTime] = useState<ApiTimeSlot | undefined>();
  const [room, setRoom] = useState<ApiRoom | undefined>();
  const [repeatType, setRepeatType] = useState<ApiBlockoutRepeatType | undefined>();
  const [repeatUntil, setRepeatUntil] = useState<Date | undefined>();
  const [repeatInterval, setRepeatInterval] = useState<number>(1);
  const [repeatDays, setRepeatDays] = useState<ApiWeekday[]>([]);
  const [reason, setReason] = useState<string>("");

  const [timeOptions, setTimeOptions] = useState<ComboBoxOption[]>([]);
  const [roomOptions, setRoomOptions] = useState<ComboBoxOption[]>([]);

  const [showConflictDialog, setShowConflictDialog] = useState(false);
  const [conflicts, setConflicts] = useState<ApiBookingAdmin[]>([]);

  const dateStr = useMemo(() => date?.toLocaleDateString("en-CA"), [date]);
  const repeatUntilStr = useMemo(() => repeatUntil?.toLocaleDateString("en-CA"), [repeatUntil]);

  const createBlockout = useCreateBlockout();

  const timeQuery = $api.useQuery("get", "/admin/time-slots");
  const roomQuery = $api.useQuery("get", "/admin/rooms");
  const blockoutConflictsQuery = $api.useQuery("post", "/admin/bookings/blockout/availability",
    {
      body: {
        date: dateStr ?? "",
        reason: { reason },
        recurrence: {
          type: repeatType ?? "none",
          interval: repeatInterval,
          end_date: repeatUntilStr ?? "",
          weekdays: repeatDays,
        },
        room_id: room?.id ?? 0,
        time_id: time?.id ?? 0,
      },
    },
    {
      enabled: false, // Only run when explicitly called via .refetch()
      cacheTime: 0, // Disable caching to always get fresh data
      refetchOnWindowFocus: true, // Prevent stale data
    }
  );

  useEffect(() => {
    if (dateStr) timeQuery.refetch();
  }, [dateStr, timeQuery]);

  useEffect(() => {
    if (dateStr && time?.id) roomQuery.refetch();
  }, [dateStr, roomQuery, time?.id]);

  useEffect(() => {
    if (timeQuery.error) {
      toast.error(timeQuery.error?.error ?? "Error loading time slots.");
      setTimeOptions([]);
    } else {
      setTimeOptions(
        timeQuery.data?.map((slot) => ({
          value: slot.id.toString(),
          label: slot.name,
        })) ?? []
      );
    }
  }, [timeQuery.data, timeQuery.error]);

  useEffect(() => {
    if (roomQuery.error) {
      toast.error(roomQuery.error?.error ?? "Error loading rooms.");
      setRoomOptions([]);
    } else {
      setRoomOptions(
        roomQuery.data?.map((room) => ({
          value: room.id.toString(),
          label: room.name,
        })) ?? []
      );
    }
  }, [roomQuery.data, roomQuery.error]);

  const toggleRepeatDay = (day: ApiWeekday) => {
    setRepeatDays((prev) =>
      prev.includes(day) ? prev.filter((d) => d !== day) : [...prev, day]
    );
  };


  const onSubmit = async (e: React.FormEvent<HTMLFormElement>) => {
    e.preventDefault();

    const recurrence: ApiBlockoutRecurrence = {
      type: repeatType ?? "none",
      interval: repeatInterval,
      end_date: repeatUntilStr ?? "",
      weekdays: repeatDays,
    };

    const body = {
      date: dateStr ?? "",
      reason: { reason },
      recurrence,
      room_id: room?.id ?? 0,
      time_id: time?.id ?? 0,
    };

    const { data, error } = await blockoutConflictsQuery.refetch();
    if (error || !data) {
      toast.error("Failed to check for conflicts.");
      return;
    }

    if (data.length > 0) {
      setConflicts(data);
      setShowConflictDialog(true);
    } else {
      createBlockout.mutate({ body });
    }
  };


  const isDisabled = () => {
    if (repeatType === "none") {
      return !date || !time || !room || !reason;
    } else if (repeatType === "daily") {
      return !date || !time || !room || !reason || !repeatUntil;
    } else if (repeatType === "weekly") {
      return (
        !date ||
        !time ||
        !room ||
        !reason ||
        !repeatUntil ||
        repeatDays.length === 0
      );
    } else {
      return true
    }
  }

  return (
    <>
      <form onSubmit={onSubmit} className="flex flex-col gap-6">
        <BlockoutDateTimeRoomSection
          date={date}
          setDate={setDate}
          time={time}
          setTime={setTime}
          room={room}
          setRoom={setRoom}
          timeOptions={timeOptions}
          roomOptions={roomOptions}
          timeQueryLoading={timeQuery.isLoading}
        />
        <BlockoutRepeatSection
          repeatType={repeatType}
          setRepeatType={setRepeatType}
          repeatUntil={repeatUntil}
          setRepeatUntil={setRepeatUntil}
          repeatInterval={repeatInterval}
          setRepeatInterval={setRepeatInterval}
          repeatDays={repeatDays}
          toggleRepeatDay={toggleRepeatDay}
          repeatTypeOptions={repeatTypeOptions}
          weekdays={weekdays}
        />
        <BlockoutReasonSection reason={reason} setReason={setReason} />
        <CreateBlockoutButton
          disabled={isDisabled()}
          isPending={createBlockout.isPending}
        />
      </form>
      <ConflictWarningDialog
        open={showConflictDialog}
        setOpen={setShowConflictDialog}
        conflicts={conflicts}
        onConfirm={() => {
          setShowConflictDialog(false);
          createBlockout.mutate({
            body: {
              date: dateStr ?? "",
              reason: { reason },
              recurrence: {
                type: repeatType ?? "none",
                interval: repeatInterval,
                end_date: repeatUntilStr ?? "",
                weekdays: repeatDays,
              },
              room_id: room?.id ?? 0,
              time_id: time?.id ?? 0,
            },
          });
        }}
      />
    </>
  );
}

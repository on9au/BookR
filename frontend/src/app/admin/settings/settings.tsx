import { Button } from "@/components/ui/button";
import { Card, CardContent, CardFooter, CardHeader, CardTitle } from "@/components/ui/card";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { Switch } from "@/components/ui/switch";
import { useUpdateSettings } from "@/hooks/use-settings";
import { $api } from "@/lib/api";
import { useEffect, useState } from "react";

// Admin Settings Page
export default function AdminSettings() {
  const settings = $api.useQuery("get", "/admin/settings");
  const updateSettings = useUpdateSettings();

  const [form, setForm] = useState({
    maxBookingsPerWeek: 0 as number | null | undefined,
    maxBookingsPerDay: 0 as number | null | undefined,
    maxDaysInAdvance: 0 as number | null | undefined,
    temporaryLockMinutes: 0,
    requireAdminApproval: false,
  });

  useEffect(() => {
    if (settings.data) {
      setForm({
        maxBookingsPerWeek: settings.data.maxBookingsPerWeek,
        maxBookingsPerDay: settings.data.maxBookingsPerDay,
        maxDaysInAdvance: settings.data.maxDaysInAdvance,
        temporaryLockMinutes: settings.data.temporaryLockMinutes,
        requireAdminApproval: settings.data.requireAdminApproval,
      });
    }
  }, [settings.data]);

  const onSubmit = (e: React.FormEvent) => {
    e.preventDefault();
    updateSettings.mutate({
      body: {
        maxBookingsPerWeek: form.maxBookingsPerWeek ?? 0,
        maxBookingsPerDay: form.maxBookingsPerDay === 0 ? null : form.maxBookingsPerDay,
        maxDaysInAdvance: form.maxDaysInAdvance === 0 ? null : form.maxDaysInAdvance,
        temporaryLockMinutes: form.temporaryLockMinutes,
        requireAdminApproval: form.requireAdminApproval,
      },
    });
  };

  return (
    <form onSubmit={onSubmit} className="flex flex-col gap-6">
      <Card>
        <CardHeader>
          <CardTitle>System Settings</CardTitle>
        </CardHeader>
        <CardContent className="flex flex-col gap-6">
          <div>
            <label className="font-medium flex items-center gap-1">
              Max Bookings Per Week<span className="text-red-500">*</span>
            </label>
            <Input
              type="number"
              value={form.maxBookingsPerWeek ?? "0"}
              className="mt-1"
              required
              onChange={(e) => setForm({ ...form, maxBookingsPerWeek: parseInt(e.target.value) })}
            />
            <p className="text-sm text-muted-foreground">Maximum number of bookings a user can make in the same calendar week (Mon–Sun). Set to 0 to disable this limit.</p>
          </div>

          <div>
            <label className="font-medium flex items-center gap-1">
              Max Bookings Per Day
            </label>
            <Input
              type="number"
              value={form.maxBookingsPerDay ?? "0"}
              className="mt-1"
              onChange={(e) => setForm({ ...form, maxBookingsPerDay: parseInt(e.target.value) })}
            />
            <p className="text-sm text-muted-foreground">Limit the number of bookings per day per user. Set to 0 to disable this limit.</p>
          </div>

          <div>
            <label className="font-medium flex items-center gap-1">
              Max Days In Advance
            </label>
            <Input
              type="number"
              value={form.maxDaysInAdvance ?? "0"}
              onChange={(e) => setForm({ ...form, maxDaysInAdvance: parseInt(e.target.value) })}
            />
            <p className="text-sm text-muted-foreground">How far in advance users can make a booking. Set to 0 to allow unlimited future dates.</p>
          </div>

          <div>
            <label className="font-medium flex items-center gap-1">
              Temporary Lock Minutes<span className="text-red-500">*</span>
            </label>
            <Input
              type="number"
              value={form.temporaryLockMinutes}
              required
              onChange={(e) => setForm({ ...form, temporaryLockMinutes: parseInt(e.target.value) })}
            />
            <p className="text-sm text-muted-foreground">How long a time slot is held after a user locks in a date, time, and room.</p>
          </div>

          <div className="flex flex-col gap-2">
            <div className="flex items-center gap-2">
              <Switch
                checked={form.requireAdminApproval}
                onCheckedChange={(v) => setForm({ ...form, requireAdminApproval: v })}
              />
              <Label>Require admin approval</Label>
            </div>
            <p className="text-sm text-muted-foreground">If enabled, bookings will require admin approval before being confirmed.</p>
          </div>
        </CardContent>
        <CardFooter>
          <Button type="submit" disabled={updateSettings.isPending}>
            {updateSettings.isPending ? "Saving..." : "Save Changes"}
          </Button>
        </CardFooter>
      </Card>
    </form>
  );
}

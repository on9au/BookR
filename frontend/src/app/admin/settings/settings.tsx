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
    max_bookings_per_week: 0 as number | null | undefined,
    max_bookings_per_day: 0 as number | null | undefined,
    max_days_in_advance: 0 as number | null | undefined,
    temporary_lock_minutes: 0,
    require_admin_approval: false,
  });

  useEffect(() => {
    if (settings.data) {
      setForm({
        max_bookings_per_week: settings.data.max_bookings_per_week,
        max_bookings_per_day: settings.data.max_bookings_per_day,
        max_days_in_advance: settings.data.max_days_in_advance,
        temporary_lock_minutes: settings.data.temporary_lock_minutes,
        require_admin_approval: settings.data.require_admin_approval,
      });
    }
  }, [settings.data]);

  const onSubmit = (e: React.FormEvent) => {
    e.preventDefault();
    updateSettings.mutate({
      body: {
        max_bookings_per_week: form.max_bookings_per_week ?? 0,
        max_bookings_per_day: form.max_bookings_per_day === 0 ? null : form.max_bookings_per_day,
        max_days_in_advance: form.max_days_in_advance === 0 ? null : form.max_days_in_advance,
        temporary_lock_minutes: form.temporary_lock_minutes,
        require_admin_approval: form.require_admin_approval,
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
              value={form.max_bookings_per_week ?? "0"}
              className="mt-1"
              required
              onChange={(e) => setForm({ ...form, max_bookings_per_week: parseInt(e.target.value) })}
            />
            <p className="text-sm text-muted-foreground">Maximum number of bookings a user can make in the same calendar week (Mon–Sun). Set to 0 to disable this limit.</p>
          </div>

          <div>
            <label className="font-medium flex items-center gap-1">
              Max Bookings Per Day
            </label>
            <Input
              type="number"
              value={form.max_bookings_per_day ?? "0"}
              className="mt-1"
              onChange={(e) => setForm({ ...form, max_bookings_per_day: parseInt(e.target.value) })}
            />
            <p className="text-sm text-muted-foreground">Limit the number of bookings per day per user. Set to 0 to disable this limit.</p>
          </div>

          <div>
            <label className="font-medium flex items-center gap-1">
              Max Days In Advance
            </label>
            <Input
              type="number"
              value={form.max_days_in_advance ?? "0"}
              onChange={(e) => setForm({ ...form, max_days_in_advance: parseInt(e.target.value) })}
            />
            <p className="text-sm text-muted-foreground">How far in advance users can make a booking. Set to 0 to allow unlimited future dates.</p>
          </div>

          <div>
            <label className="font-medium flex items-center gap-1">
              Temporary Lock Minutes<span className="text-red-500">*</span>
            </label>
            <Input
              type="number"
              value={form.temporary_lock_minutes}
              required
              onChange={(e) => setForm({ ...form, temporary_lock_minutes: parseInt(e.target.value) })}
            />
            <p className="text-sm text-muted-foreground">How long a time slot is held after a user locks in a date, time, and room.</p>
          </div>

          <div className="flex flex-col gap-2">
            <div className="flex items-center gap-2">
              <Switch
                checked={form.require_admin_approval}
                onCheckedChange={(v) => setForm({ ...form, require_admin_approval: v })}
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

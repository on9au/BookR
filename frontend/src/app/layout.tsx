import { Outlet } from "react-router";
import { Toaster } from "sonner";

export default function RootLayout() {
  return (
    <div className="font-sans antialiased">
      <Toaster richColors />
      <Outlet />
    </div>
  );
}

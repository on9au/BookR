import { Outlet } from "react-router";
import { Toaster } from "sonner";

export default function RootLayout() {
  return (
    <div className="min-h-svh w-svw overscroll-none font-sans antialiased">
      <Toaster richColors />
      <Outlet />
    </div>
  );
}

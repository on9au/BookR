import { Outlet } from "react-router";
import { Toaster } from "sonner";

export default function RootLayout() {
  return (
    <div className=" overscroll-none font-sans antialiased">
      <Toaster richColors />
      <Outlet />
    </div>
  );
}

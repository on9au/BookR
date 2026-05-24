import { Outlet } from "react-router";

export default function AuthLayout() {
  return (
    <div className="min-h-svh w-svw flex flex-col items-center justify-center gap-6 p-6 md:p-10">
      <div className="flex w-full max-w-sm flex-col gap-6">
        <a href="#" className="flex items-center gap-2 self-center font-medium">
          <div className="text-primary-foreground flex size-8 items-center justify-center rounded-md">
            <img src="/BOOKR_LOGO.png" alt="BookR logo" />
          </div>
          <h4 className="font-bold tracking-tight text-primary">
            BookR
          </h4>
        </a>
        <Outlet />
      </div>
    </div>

  )
}

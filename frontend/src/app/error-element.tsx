import { isRouteErrorResponse, useRouteError } from "react-router";
import { Toaster } from "sonner";

type ErrorLayoutProps = {
  children: React.ReactNode;
};

function ErrorLayout({ children }: ErrorLayoutProps) {
  return (
    <div className="flex min-h-svh flex-col items-center justify-center gap-6 p-6 md:p-10">
      <div className="flex w-full max-w-sm flex-col gap-6">
        <a href="#" className="flex items-center gap-2 self-center font-medium">
          <div className="text-primary-foreground flex size-8 items-center justify-center rounded-md">
            <img src="/BOOKR_LOGO.png" alt="BookR logo" />
          </div>
          <h4 className="font-bold tracking-tight text-primary">
            BookR
          </h4>
        </a>
        {children}
      </div>
    </div>
  )
}

export default function ErrorElement() {
  const error = useRouteError();

  if (isRouteErrorResponse(error)) {
    return (
      <div className="min-h-svh w-svw overscroll-none font-sans antialiased">
        <Toaster richColors />
        <ErrorLayout>
          <div className="text-center">
            <h1 className="mb-1">Error {error.status}</h1>
            <p className="mb-1">{error.statusText}</p>
            <pre>{error.data}</pre>
          </div>
        </ErrorLayout>
      </div>
    );
  } else if (error instanceof Error) {
    return (
      <div className="min-h-svh w-svw overscroll-none font-sans antialiased">
        <Toaster richColors />
        <ErrorLayout>
          <div className="text-center">
            <h1 className="mb-1">Error</h1>
            <p className="mb-1">{error.message}</p>
            <pre>{error.stack}</pre>
          </div>
        </ErrorLayout>
      </div>
    );
  } else {
    return (<div className="min-h-svh w-svw overscroll-none font-sans antialiased">
      <Toaster richColors />
      <ErrorLayout>
        <div className="text-center">
          <h1 className="mb-1">An unknown error occurred.</h1>
        </div>
      </ErrorLayout>
    </div>)
  }
}

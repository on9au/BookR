import { createBrowserRouter } from "react-router";
import RootLayout from "./layout";
import LoginPage from "./auth/login";
import RegisterPage from "./auth/register";
import AuthLayout from "./auth/layout";
import ErrorElement from "./error-element";
import Root from "./root";

export const router = createBrowserRouter([
  {
    path: "/",
    element: <RootLayout />,
    errorElement: <ErrorElement />,
    children: [
      // Auth routes
      {
        element: <AuthLayout />,
        children: [
          {
            index: true,
            element: <Root />,
          },
          {
            path: "/login",
            element: <LoginPage />,
          },
          {
            path: "/register",
            element: <RegisterPage />,
          }

        ],
      }
    ],
  },
]);

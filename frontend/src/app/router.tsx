import { createBrowserRouter } from "react-router";
import Layout from "./layout";
import LoginPage from "./auth/login";
import RegisterPage from "./auth/register";
import AuthLayout from "./auth/layout";
import ErrorElement from "./error-element";

export const router = createBrowserRouter([
  {
    path: "/",
    element: <Layout />,
    children: [
      // Auth routes
      {
        element: <AuthLayout />,
        children: [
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
    errorElement: <ErrorElement />
  },
]);

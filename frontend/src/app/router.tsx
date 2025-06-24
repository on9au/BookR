import { createBrowserRouter } from "react-router";
import Layout from "./layout";
import LoginPage from "./auth/login";

export const router = createBrowserRouter([
  {
    path: "/",
    element: <Layout />,
    children: [
      {
        path: "/login",
        element: <LoginPage />,
      },
    ],
  },
]);

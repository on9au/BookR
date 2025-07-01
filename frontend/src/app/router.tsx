import { createBrowserRouter, Navigate } from "react-router";
import RootLayout from "./layout";
import LoginPage from "./auth/login";
import RegisterPage from "./auth/register";
import AuthLayout from "./auth/layout";
import ErrorElement from "./error-element";
import Root from "./root";
import RequireAuth from "./require-auth";
import StudentLayout from "./student/layout";
import RequireNoAuth from "./require-unauth";
import LogoutPage from "./auth/logout";
import AdminLayout from "./admin/layout";
import RequireRole from "./require-role";
import BookingsPage from "./student/bookings";
import DateTimeRoomSelect from "./student/create-booking/date-time-room";
import StudentHomePage from "./student/home";
import AdminHomePage from "./admin/home";

export const router = createBrowserRouter([
  {
    path: "/",
    element: <RootLayout />,
    errorElement: <ErrorElement />,
    children: [
      // Guarded Auth routes
      {
        element: (
          <RequireNoAuth>
            <AuthLayout />
          </RequireNoAuth>
        ),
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
      },
      // Unguarded Auth routes
      {
        element: (
          <AuthLayout />
        ),
        children: [
          {
            path: "/logout",
            element: <LogoutPage />,
          }
        ]
      },
      // Student routes
      {
        path: "/student",
        element: (
          <RequireAuth>
            <StudentLayout />
          </RequireAuth>
        ),
        children: [
          {
            index: true,
            element: <Navigate to="/student/home" />
          },
          {
            path: "home",
            element: <StudentHomePage />,
            handle: { breadcrumb: "Home" },
          },
          {
            path: "bookings",
            handle: { breadcrumb: "Bookings" },
            children: [
              {
                index: true,
                element: <BookingsPage />,
              },
              {
                path: "new",
                element: <DateTimeRoomSelect />,
                handle: { breadcrumb: "New Booking" },
              },
              {
                path: ":bookingId",
                element: <div>test</div>,
                handle: { breadcrumb: "Booking Details" },
              }
            ]
          },

        ]
      },
      // Admin routes
      {
        path: "/admin",
        element: (
          <RequireRole role="Admin">
            <AdminLayout />
          </RequireRole>
        ),
        children: [
          {
            index: true,
            element: <Navigate to="/admin/home" />
          },
          {
            path: "home",
            element: <AdminHomePage />,
            handle: { breadcrumb: "Home" },
          }
        ]
      }
    ],
  },
]);

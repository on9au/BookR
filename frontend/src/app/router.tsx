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
import StudentBookingsPage from "./student/bookings";
import DateTimeRoomSelect from "./student/create-booking/date-time-room";
import StudentHomePage from "./student/home";
import AdminHomePage from "./admin/home";
import DetailForm from "./student/create-booking/detail-form";
import BookingConfirmation from "./student/create-booking/confirmation";
import StudentBookingIdPage from "./student/booking-id";
import AdminBookingsPage from "./admin/bookings/bookings";
import AdminBookingIdPage from "./admin/bookings/booking-id";
import AdminRoomsPage from "./admin/rooms/rooms";
import AdminTimeSlotsPage from "./admin/time-slots/time-slots";
import AdminSettings from "./admin/settings/settings";
import AdminConditionsPage from "./admin/conditions/conditions";
import AdminCreateBlockout from "./admin/bookings/new-blockout";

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
            handle: { breadcrumb: "Home", title: "Home" }
          },
          {
            path: "bookings",
            handle: { breadcrumb: "Bookings", title: "Bookings" },
            children: [
              {
                index: true,
                element: <StudentBookingsPage />,
              },
              {
                path: "new",
                handle: { breadcrumb: "New Booking", title: "New Booking" },
                children: [
                  {
                    index: true,
                    element: <DateTimeRoomSelect />,
                  },
                  {
                    path: ":lockId",
                    element: <DetailForm />,
                  },
                  {
                    path: "completed",
                    element: <BookingConfirmation />,
                  }
                ]
              },
              {
                path: ":bookingId",
                element: <StudentBookingIdPage />,
                handle: { breadcrumb: "Booking Details", title: "Booking Details" }
              }
            ]
          },

        ]
      },
      // Admin routes
      {
        path: "/admin",
        element: (
          <RequireRole role="admin">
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
            handle: { breadcrumb: "Home", title: "Home" }
          },
          {
            path: "bookings",
            handle: { breadcrumb: "Bookings", title: "Bookings" },
            children: [
              {
                index: true,
                element: <AdminBookingsPage />
              },
              {
                path: "new-blockout",
                element: <AdminCreateBlockout />,
                handle: {
                  breadcrumb: "New Blockout",
                  title: "New Blockout"
                }
              },
              {
                path: ":bookingId",
                element: <AdminBookingIdPage />,
                handle: {
                  breadcrumb: "Manage Booking",
                  title: "Manage Booking"
                }
              }
            ]
          },
          {
            path: "time-slots",
            handle: { breadcrumb: "Time Slots", title: "Time Slots" },
            children: [
              {
                index: true,
                element: <AdminTimeSlotsPage />,
              },
            ]
          },
          {
            path: "rooms",
            handle: { breadcrumb: "Rooms", title: "Rooms" },
            children: [
              {
                index: true,
                element: <AdminRoomsPage />,
              },
            ]
          },
          {
            path: "conditions",
            handle: { breadcrumb: "Conditions", title: "Conditions" },
            children: [
              {
                index: true,
                element: <AdminConditionsPage />,
              },
            ]
          },
          // {
          //   path: "users",
          //   handle: { breadcrumb: "Users" },
          //   children: [
          //     {
          //       index: true,
          //       element: <div>todo!</div>
          //     },
          //   ]
          // },
          {
            path: "settings",
            handle: { breadcrumb: "Settings", title: "Settings" },
            children: [
              {
                index: true,
                element: <AdminSettings />,
              },
            ]
          },
          // {
          //   path: "logs",
          //   handle: { breadcrumb: "Logs" },
          //   children: [
          //     {
          //       index: true,
          //       element: <div>todo!</div>
          //     },
          //   ]
          // }
        ]
      }
    ],
  },
]);

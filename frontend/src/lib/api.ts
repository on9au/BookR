// Centralized API fetch function
import createClient from "openapi-fetch";
import type { paths } from "@/types/api";

export const client = createClient<paths>({
  baseUrl: "/api", // using vite proxy (or nginx proxy in production)
  credentials: "include", // for cookie auth
});

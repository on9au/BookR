// Centralized API fetch function
import createFetchClient from "openapi-fetch";
import createClient from "openapi-react-query";
import type { paths } from "@/types/api";

export const client = createFetchClient<paths>({
  baseUrl: "/api", // using vite proxy (or nginx proxy in production)
  credentials: "include", // for cookie auth
});

export const reactQueryClient = createClient(client)

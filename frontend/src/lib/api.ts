// Centralized API fetch function
import createFetchClient from "openapi-fetch";
import createClient from "openapi-react-query";
import type { paths } from "@/types/api";
import { QueryClient } from "@tanstack/react-query";

// Fetch client for the API. Uses the OpenAPI schema automatically generated from the backend.
export const client = createFetchClient<paths>({
  baseUrl: "/api", // using vite proxy (or nginx proxy in production)
  credentials: "include", // for cookie auth
});

// Middleware to return errors if the response is not OK
// Fixes an issue where client doesnt throw errors unless a response from the API is received
client.use({
  async onResponse({ response }) {
    if (!response.ok) {
      const text = await response.text();
      let error: unknown;
      try {
        error = JSON.parse(text);
      } catch {
        error = new Error(`Unexpected HTTP ${response.status}: ${text || "no body"}`);
      }
      throw error;
    }

    return response;
  }
});

// React Query client for the API. Built from the OpenAPI schema.
export const $api = createClient(client)

// React Query client instance for managing API requests and caching.
export const queryClient = new QueryClient({
  defaultOptions: {
    queries: {
      staleTime: 60_000,
      refetchOnWindowFocus: false,
      retry: 0,
    },
  },
});

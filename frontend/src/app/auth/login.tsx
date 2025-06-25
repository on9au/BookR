import { LoginForm } from "@/components/login-form";
import { client } from "@/lib/api";
import { useState } from "react";
import { useNavigate } from "react-router";
import { toast } from "sonner";

export default function LoginPage() {
  const [username, setUsername] = useState('');
  const [password, setPassword] = useState('');
  const navigate = useNavigate();

  async function handleLogin(e: React.FormEvent<HTMLFormElement>) {
    e.preventDefault();

    try {
      const { data, error, response } = await client.POST("/auth/login", {
        body: { username, password },
      });

      if (data) {
        // Successful login
        navigate("/dashboard")
      } else if (response.status === 401) {
        // Unauthorized, wrong credentials
        toast.error("Invalid username or password. Please try again.");
      } else {
        toast.error(error ? error.error : "An unexpected error occurred. Please try again later.");
      }
    } catch (err) {
      console.error("Login error:", err);

      // If it is a network error
      if (err instanceof Error) {
        toast.error(`Network error: ${err.message}`);
      } else {
        toast.error("An unexpected error occurred. Please try again later.");

      }
    }
  }

  return (
    <div className="flex min-h-svh flex-col items-center justify-center gap-6 p-6 md:p-10">
      <div className="flex w-full max-w-sm flex-col gap-6">
        <a href="#" className="flex items-center gap-2 self-center font-medium">
          <div className="text-primary-foreground flex size-8 items-center justify-center rounded-md">
            <img src="/MDP_LOGO.png" alt="Logo" />
          </div>
          <h4 className="font-bold tracking-tight text-primary">
            BookR
          </h4>
        </a>
        <LoginForm
          username={username}
          password={password}
          onUsernameChange={(e) => setUsername(e.target.value)}
          onPasswordChange={(e) => setPassword(e.target.value)}
          onSubmit={handleLogin}
        />
      </div>
    </div>
  );
}

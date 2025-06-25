import { LoginForm } from "@/components/login-form";
import { client } from "@/lib/api";
import { useState } from "react";
import { useNavigate } from "react-router";
import { toast } from "sonner";

export default function LoginPage() {
  const [username, setUsername] = useState('');
  const [password, setPassword] = useState('');
  const [loading, setLoading] = useState(false); // spinner on button
  const navigate = useNavigate();

  async function handleLogin(e: React.FormEvent<HTMLFormElement>) {
    e.preventDefault();

    setLoading(true);

    try {
      const { error, response } = await client.POST("/auth/login", {
        body: { username, password },
      });

      if (response.ok) {
        // Successful login
        navigate("/dashboard")
      } else if (response.status === 401) {
        // Unauthorized, wrong credentials
        toast.error("Invalid username or password. Please try again.");
      } else {
        console.error("Login error:", error, response);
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

    setLoading(false);
  }

  return (
    <LoginForm
      username={username}
      password={password}
      loading={loading}
      onUsernameChange={(e) => setUsername(e.target.value)}
      onPasswordChange={(e) => setPassword(e.target.value)}
      onSubmit={handleLogin}
    />
  );
}

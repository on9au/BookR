import { RegisterForm } from "@/components/register-form";
import { client } from "@/lib/api";
import { useState } from "react";
import { useNavigate } from "react-router";
import { toast } from "sonner";

export default function RegisterPage() {
  const [name, setName] = useState('');
  const [username, setUsername] = useState('');
  const [password, setPassword] = useState('');
  const [confirmPassword, setConfirmPassword] = useState('');
  const [loading, setLoading] = useState(false); // spinner on button
  const navigate = useNavigate();

  async function handleLogin(e: React.FormEvent<HTMLFormElement>) {
    e.preventDefault();

    setLoading(true);

    try {
      const { error, response } = await client.POST("/auth/register", {
        body: { name, username, password },
      });

      if (response.ok) {
        // Successful login
        navigate("/dashboard")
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
    <RegisterForm
      name={name}
      username={username}
      password={password}
      confirmPassword={confirmPassword}
      loading={loading}
      onNameChange={(e) => setName(e.target.value)}
      onUsernameChange={(e) => setUsername(e.target.value)}
      onPasswordChange={(e) => setPassword(e.target.value)}
      onConfirmPasswordChange={(e) => setConfirmPassword(e.target.value)}
      onSubmit={handleLogin}
    />
  );
}

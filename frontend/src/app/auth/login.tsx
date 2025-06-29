import { LoginForm } from "@/components/auth/login-form";
import { useLogin } from "@/hooks/use-auth";
import { useState } from "react";

export default function LoginPage() {
  const [username, setUsername] = useState('');
  const [password, setPassword] = useState('');
  const login = useLogin();

  async function handleLogin(e: React.FormEvent<HTMLFormElement>) {
    e.preventDefault();
    login.mutate({ body: { username, password } });
  }

  return (
    <LoginForm
      username={username}
      password={password}
      loading={login.isPending}
      onUsernameChange={(e) => setUsername(e.target.value)}
      onPasswordChange={(e) => setPassword(e.target.value)}
      onSubmit={handleLogin}
    />
  );
}

import { RegisterForm } from "@/components/auth/register-form";
import { useRegister } from "@/hooks/use-auth";
import { useState } from "react";

export default function RegisterPage() {
  const [name, setName] = useState('');
  const [username, setUsername] = useState('');
  const [password, setPassword] = useState('');
  const [confirmPassword, setConfirmPassword] = useState('');
  const register = useRegister();

  async function handleRegister(e: React.FormEvent<HTMLFormElement>) {
    e.preventDefault();
    register.mutate({ body: { name, username, password } });
  }
  return (
    <RegisterForm
      name={name}
      username={username}
      password={password}
      confirmPassword={confirmPassword}
      loading={register.isPending}
      onNameChange={(e) => setName(e.target.value)}
      onUsernameChange={(e) => setUsername(e.target.value)}
      onPasswordChange={(e) => setPassword(e.target.value)}
      onConfirmPasswordChange={(e) => setConfirmPassword(e.target.value)}
      onSubmit={handleRegister}
    />
  );
}

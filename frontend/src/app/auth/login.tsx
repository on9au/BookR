import { Button } from "@/components/ui/button";
import { Card } from "@/components/ui/card";
import { Input } from "@/components/ui/input";
import { useState } from "react";

export default function Login() {
  const [username, setUsername] = useState('');
  const [password, setPassword] = useState('');

  const handleLogin = async () => {
    const res = await fetch('/auth/login', {
      method: 'POST',
      credentials: 'include',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ username, password }),
    });

    if (res.ok) {
      window.location.href = '/student'; // or admin if admin
    } else {
      alert('Login failed');
    }
  }


  return (
    <Card className="w-[400px] mx-auto mt-32 p-6 space-y-4">
      <h2 className="text-xl font-bold">Login</h2>
      <Input placeholder="Username" onChange={e => setUsername(e.target.value)} />
      <Input placeholder="Password" type="password" onChange={e => setPassword(e.target.value)} />
      <Button className="w-full" onClick={handleLogin}>Login</Button>
    </Card>
  );
}

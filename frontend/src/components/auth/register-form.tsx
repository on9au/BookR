import { cn } from "@/lib/utils"
import { Button } from "@/components/ui/button"
import {
  Card,
  CardContent,
  CardDescription,
  CardHeader,
  CardTitle,
} from "@/components/ui/card"
import { Input } from "@/components/ui/input"
import { Label } from "@/components/ui/label"
import { AlertCircle, LoaderCircle } from 'lucide-react'
import zxcvbn from 'zxcvbn' // Import zxcvbn for password strength checking

type RegisterFormProps = {
  name: string;
  username: string;
  password: string;
  confirmPassword: string;
  loading?: boolean;
  onNameChange: (e: React.ChangeEvent<HTMLInputElement>) => void;
  onUsernameChange: (e: React.ChangeEvent<HTMLInputElement>) => void;
  onPasswordChange: (e: React.ChangeEvent<HTMLInputElement>) => void;
  onConfirmPasswordChange: (e: React.ChangeEvent<HTMLInputElement>) => void;
  onSubmit: (e: React.FormEvent<HTMLFormElement>) => Promise<void>;
  className?: string;
};

export function RegisterForm({
  name,
  username,
  password,
  confirmPassword,
  loading,
  onNameChange,
  onUsernameChange,
  onPasswordChange,
  onConfirmPasswordChange,
  onSubmit,
  className,
}: RegisterFormProps) {
  // Check if passwords match and whether to show an error
  const passwordsMatch = password === confirmPassword;
  const showError = confirmPassword.length > 0 && !passwordsMatch;

  // Check password strength (zxcvbn)
  const passwordScore = zxcvbn(password).score;

  // Determine if the password is strong enough (score 3 or higher)
  const passwordStrongEnough = passwordScore >= 3;

  return (
    <div className={cn("flex flex-col gap-6 transition-all duration-300", className)}>
      <Card>
        <CardHeader className="text-center">
          <CardTitle className="text-xl">Welcome</CardTitle>
          <CardDescription>
            Create your account to get started
          </CardDescription>
        </CardHeader>
        <CardContent>
          <form onSubmit={onSubmit}>
            <div className="grid gap-6">
              <div className="grid gap-6">
                <div className="grid gap-3">
                  <Label htmlFor="email">Name</Label>
                  <Input
                    id="name"
                    type="text"
                    placeholder="John Doe"
                    value={name}
                    onChange={onNameChange}
                    required
                  />
                </div>
                <div className="grid gap-3">
                  <Label htmlFor="email">Username</Label>
                  <Input
                    id="username"
                    type="text"
                    placeholder="ABC0001"
                    value={username}
                    onChange={onUsernameChange}
                    required
                  />
                </div>
                <div className="grid gap-3">
                  <div className="flex items-center">
                    <Label htmlFor="password">Password</Label>
                  </div>
                  <Input
                    id="password"
                    type="password"
                    value={password}
                    onChange={onPasswordChange}
                    required
                  />
                </div>
                {
                  password.length > 0 && (
                    <div
                      className={cn(
                        "overflow-hidden transition-all duration-300",
                        password.length > 0 ? "opacity-100 mt-1.5" : "max-h-0 opacity-0"
                      )}
                    >
                      <div className="rounded-full bg-muted/40">
                        <div
                          className={cn("h-2 rounded-full transition-all duration-300", {
                            "w-1/5 bg-red-500": passwordScore === 0,
                            "w-2/5 bg-orange-500": passwordScore === 1,
                            "w-3/5 bg-yellow-500": passwordScore === 2,
                            "w-4/5 bg-green-400": passwordScore === 3,
                            "w-full bg-green-600": passwordScore === 4,
                          })}
                        />
                      </div>
                      <p className="text-xs text-muted-foreground mt-1">
                        {["Too weak", "Weak", "Okay", "Strong", "Excellent"][passwordScore]}
                      </p>
                      {zxcvbn(password).feedback.warning && password.length > 0 && (
                        <p className="text-xs text-muted-foreground mt-1 transition-all duration-300">
                          {zxcvbn(password).feedback.warning}
                        </p>
                      )}
                    </div>
                  )
                }
                <div className="grid gap-1.5">
                  <div className="flex items-center">
                    <Label htmlFor="confirmPassword">Confirm Password</Label>
                  </div>
                  <div className="relative">
                    <Input
                      id="confirmPassword"
                      type="password"
                      value={confirmPassword}
                      onChange={onConfirmPasswordChange}
                      required
                      className={cn(
                        showError ? "border-destructive pr-10" : "",
                        "transition-colors"
                      )}
                    />
                    {showError && (
                      <AlertCircle
                        className="absolute right-2 top-1/2 -translate-y-1/2 text-destructive h-4 w-4"
                        strokeWidth={1.5}
                      />
                    )}
                  </div>
                  {showError && (
                    <p className="text-sm text-destructive">Passwords do not match.</p>
                  )}
                </div>
                <Button
                  type="submit"
                  disabled={loading || !passwordStrongEnough || !passwordsMatch || !(name.length > 0)}
                  className="w-full flex items-center justify-center gap-2 transition-all"
                >
                  {loading && (
                    <LoaderCircle className="h-4 w-4 animate-spin" />
                  )}
                  {loading ? "Registering..." : "Register"}
                </Button>
              </div>
            </div>
          </form>
        </CardContent>
      </Card>
    </div>
  )
}

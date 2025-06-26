import { useEffect } from "react";
import { useNavigate } from "react-router";

// This page just redirects to the login page
export default function Root() {
  const navigate = useNavigate();

  useEffect(() => {
    navigate("/login")
  }, [navigate])

  return (
    <h4 className="text-center text-2xl font-bold tracking-tight text-primary">
      Redirecting to login page...
    </h4>
  )
}

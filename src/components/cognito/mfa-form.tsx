"use client";

import { zodResolver } from "@hookform/resolvers/zod";
import { invoke } from "@tauri-apps/api/core";
import { useState } from "react";
import { useForm } from "react-hook-form";
import { toast } from "sonner";

import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { cognitoMfaSchema, type CognitoMfaValues } from "@/lib/validations";

export function CognitoMfaForm({
  username,
  mfaSession,
  onVerified,
  onBackToLogin,
}: {
  username: string;
  mfaSession: string;
  onVerified: () => void;
  onBackToLogin: () => void;
}) {
  const [loading, setLoading] = useState(false);
  const {
    register,
    handleSubmit,
    formState: { errors },
  } = useForm<CognitoMfaValues>({
    resolver: zodResolver(cognitoMfaSchema),
    defaultValues: { code: "" },
  });

  const onSubmit = async (values: CognitoMfaValues) => {
    setLoading(true);
    try {
      await invoke("cognito_confirm_mfa", {
        input: { username, mfaSession, code: values.code },
      });
      onVerified();
    } catch (err) {
      toast.error(err instanceof Error ? err.message : String(err));
    } finally {
      setLoading(false);
    }
  };

  return (
    <>
      <h1 className="mt-6 font-heading text-3xl font-semibold">
        Verificación en dos pasos
      </h1>
      <p className="mt-2 text-sm text-muted-foreground">
        Ingresa el código de 6 dígitos de tu app Authenticator (Google
        Authenticator, Authy, etc.) para{" "}
        <span className="font-medium text-foreground">{username}</span>.
      </p>
      <form onSubmit={handleSubmit(onSubmit)} className="mt-8 space-y-4">
        <div className="space-y-2">
          <Label htmlFor="mfaCode">Código</Label>
          <Input
            id="mfaCode"
            inputMode="numeric"
            autoComplete="one-time-code"
            maxLength={6}
            {...register("code")}
          />
          {errors.code && (
            <p className="text-xs text-destructive">{errors.code.message}</p>
          )}
        </div>
        <Button type="submit" className="w-full" disabled={loading}>
          {loading ? "Verificando..." : "Verificar"}
        </Button>
      </form>
      <button
        type="button"
        onClick={onBackToLogin}
        className="mt-4 w-full text-center text-sm text-muted-foreground underline-offset-4 hover:underline"
      >
        Volver a iniciar sesión
      </button>
    </>
  );
}

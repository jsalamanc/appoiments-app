"use client";

import { standardSchemaResolver } from "@hookform/resolvers/standard-schema";
import { useEffect, useState } from "react";
import { useForm } from "react-hook-form";
import { toast } from "sonner";

import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import { createCustomer, updateCustomer } from "@/lib/customers";
import { customerSchema, type CustomerValues } from "@/lib/validations";
import type { Customer } from "@/types/database";

type CustomerFormDialogProps = {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  /** Ausente (o `null`) crea un cliente nuevo; presente lo edita. */
  customer?: Customer | null;
  onSuccess: (customer: Customer) => void;
};

const EMPTY_VALUES: CustomerValues = {
  name: "",
  email: "",
  phone: "",
  document: "",
  birth_date: "",
  sex: "",
  address: "",
};

function valuesFromCustomer(customer: Customer): CustomerValues {
  return {
    name: customer.name,
    email: customer.email ?? "",
    phone: customer.phone,
    document: customer.document ?? "",
    birth_date: customer.birth_date ?? "",
    sex: customer.sex ?? "",
    address: customer.address ?? "",
  };
}

export function CustomerFormDialog({
  open,
  onOpenChange,
  customer,
  onSuccess,
}: CustomerFormDialogProps) {
  const [loading, setLoading] = useState(false);
  const isEdit = Boolean(customer);

  const {
    register,
    handleSubmit,
    reset,
    watch,
    setValue,
    formState: { errors },
  } = useForm<CustomerValues>({
    resolver: standardSchemaResolver(customerSchema),
    defaultValues: customer ? valuesFromCustomer(customer) : EMPTY_VALUES,
  });

  useEffect(() => {
    if (open) {
      reset(customer ? valuesFromCustomer(customer) : EMPTY_VALUES);
    }
  }, [open, customer, reset]);

  const save = async (values: CustomerValues) => {
    setLoading(true);
    try {
      const saved = customer
        ? await updateCustomer(customer.id, values)
        : await createCustomer(values);
      toast.success(customer ? "Cliente actualizado" : "Cliente creado");
      onOpenChange(false);
      onSuccess(saved);
    } catch (err) {
      toast.error(err instanceof Error ? err.message : "Error al guardar");
    } finally {
      setLoading(false);
    }
  };

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent className="sm:max-w-md">
        <DialogHeader>
          <DialogTitle>{isEdit ? "Editar cliente" : "Nuevo cliente"}</DialogTitle>
          <DialogDescription>
            {isEdit
              ? "Actualiza los datos de contacto y documento del cliente."
              : "Registra un cliente nuevo."}
          </DialogDescription>
        </DialogHeader>

        <form onSubmit={handleSubmit(save)} className="space-y-4">
          <div className="space-y-2">
            <Label htmlFor="customer-name">Nombre</Label>
            <Input id="customer-name" {...register("name")} />
            {errors.name && (
              <p className="text-xs text-destructive">{errors.name.message}</p>
            )}
          </div>

          <div className="space-y-2">
            <Label htmlFor="customer-email">Correo (opcional)</Label>
            <Input
              id="customer-email"
              type="email"
              autoComplete="email"
              {...register("email")}
            />
            {errors.email && (
              <p className="text-xs text-destructive">{errors.email.message}</p>
            )}
          </div>

          <div className="space-y-2">
            <Label htmlFor="customer-phone">Teléfono</Label>
            <Input
              id="customer-phone"
              type="tel"
              autoComplete="tel"
              {...register("phone")}
            />
            {errors.phone && (
              <p className="text-xs text-destructive">{errors.phone.message}</p>
            )}
          </div>

          <div className="space-y-2">
            <Label htmlFor="customer-document">Documento (opcional)</Label>
            <Input id="customer-document" {...register("document")} />
            {errors.document && (
              <p className="text-xs text-destructive">
                {errors.document.message}
              </p>
            )}
          </div>

          <div className="grid grid-cols-2 gap-4">
            <div className="space-y-2">
              <Label htmlFor="customer-birth-date">
                Fecha de nacimiento (opcional)
              </Label>
              <Input
                id="customer-birth-date"
                type="date"
                {...register("birth_date")}
              />
              {errors.birth_date && (
                <p className="text-xs text-destructive">
                  {errors.birth_date.message}
                </p>
              )}
            </div>

            <div className="space-y-2">
              <Label htmlFor="customer-sex">Sexo (opcional)</Label>
              <Select
                value={watch("sex") || "none"}
                onValueChange={(value: string | null) =>
                  setValue(
                    "sex",
                    !value || value === "none" ? "" : (value as "M" | "F" | "O"),
                    { shouldDirty: true }
                  )
                }
              >
                <SelectTrigger id="customer-sex">
                  <SelectValue placeholder="Selecciona" />
                </SelectTrigger>
                <SelectContent>
                  <SelectItem value="none">Sin especificar</SelectItem>
                  <SelectItem value="F">Femenino</SelectItem>
                  <SelectItem value="M">Masculino</SelectItem>
                  <SelectItem value="O">Otro</SelectItem>
                </SelectContent>
              </Select>
              {errors.sex && (
                <p className="text-xs text-destructive">{errors.sex.message}</p>
              )}
            </div>
          </div>

          <div className="space-y-2">
            <Label htmlFor="customer-address">Dirección (opcional)</Label>
            <Input id="customer-address" {...register("address")} />
            {errors.address && (
              <p className="text-xs text-destructive">
                {errors.address.message}
              </p>
            )}
          </div>

          <div className="flex justify-end gap-2 pt-2">
            <Button
              type="button"
              variant="outline"
              onClick={() => onOpenChange(false)}
            >
              Cancelar
            </Button>
            <Button type="submit" disabled={loading}>
              {loading ? "Guardando..." : "Guardar"}
            </Button>
          </div>
        </form>
      </DialogContent>
    </Dialog>
  );
}

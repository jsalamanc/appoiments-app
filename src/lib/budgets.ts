import { invoke } from "@tauri-apps/api/core";

/**
 * Presupuestos (planes de tratamiento) son creados/editados/aprobados
 * exclusivamente en la app web -- el escritorio solo los lee para ofrecer
 * "¿esta cita corresponde a un presupuesto?" al completar una venta (ver
 * src-tauri/src/commands/budgets.rs).
 */
export type BudgetItemOption = {
  budget_id: string;
  budget_title: string;
  item_id: string;
  item_name: string;
  unit_price: number;
  remaining_quantity: number;
};

export type BudgetStatus =
  | "draft"
  | "sent"
  | "approved"
  | "completed"
  | "expired"
  | "rejected";

export type BudgetItem = {
  id: string;
  budget_id: string;
  item_type: "product" | "service" | "package" | "custom";
  product_id: string | null;
  service_id: string | null;
  package_id: string | null;
  name: string;
  unit_price: number;
  quantity: number;
  consumed_quantity: number;
  line_total: number;
  created_at: string;
};

export type BudgetWithItems = {
  id: string;
  customer_id: string;
  title: string;
  notes: string | null;
  total: number;
  status: BudgetStatus;
  expires_after_days: number | null;
  last_activity_at: string | null;
  created_by: string | null;
  sent_at: string | null;
  decided_at: string | null;
  decided_by: string | null;
  created_at: string;
  updated_at: string;
  items: BudgetItem[];
};

const BUDGET_STATUS_LABELS: Record<BudgetStatus, string> = {
  draft: "Borrador",
  sent: "Enviado",
  approved: "Aprobado",
  completed: "Completado",
  expired: "Vencido",
  rejected: "Rechazado",
};

export function formatBudgetStatus(status: string): string {
  return BUDGET_STATUS_LABELS[status as BudgetStatus] ?? status;
}

export async function listCustomerActiveBudgetItems(
  customerId: string
): Promise<BudgetItemOption[]> {
  return invoke<BudgetItemOption[]>("list_customer_active_budget_items", {
    customerId,
  });
}

export async function listCustomerBudgets(
  customerId: string
): Promise<BudgetWithItems[]> {
  return invoke<BudgetWithItems[]>("list_customer_budgets", { customerId });
}

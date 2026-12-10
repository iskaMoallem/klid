import type { AppError } from "../bindings";
import { he } from "../i18n/he";

export function isAppError(value: unknown): value is AppError {
  return (
    typeof value === "object" &&
    value !== null &&
    "kind" in value &&
    typeof value.kind === "string" &&
    value.kind !== "unknown" &&
    Object.hasOwn(he.errors, value.kind)
  );
}

export function errorMessage(error: unknown): string {
  return isAppError(error) ? he.errors[error.kind] : he.errors.unknown;
}

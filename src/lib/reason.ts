/**
 * The words of an error the back end gave: the `reason` its typed errors carry, else the error as `String` writes
 * it, as the webview wrote them before. A command's failure reaches the webview as a thrown value, which TypeScript
 * cannot type.
 */
export function reasonOf(error: unknown): string {
  if (typeof error === "object" && error !== null && "reason" in error && typeof error.reason === "string") {
    return error.reason;
  }
  return String(error);
}

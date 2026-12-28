import type { Diagnostic as CmDiagnostic } from "@codemirror/lint";
import type { Text } from "@codemirror/state";

export interface RustDiagnostic {
  line: number;
  col: number;
  end_line: number;
  end_col: number;
  severity: "error" | "warning";
  code: string | null;
  message: string;
  help: string | null;
}

const STEWARD_DICTIONARY: Record<string, string> = {
  E0308:
    "Type mismatch (`E0308`). Unlike Python/JS, Rust never auto-converts types—check if you mixed `i32`/`f64`, `&str`/`String`, or left a stray `;` on the last line (which returns `()`).",
  E0382:
    "Used after move (`E0382`). Handing a `String` or `Vec` away moves ownership—borrow it with `&` instead, or call `.clone()` if you truly need two copies.",
  E0384:
    "Cannot edit immutable variable (`E0384`). Rust `let` is like JS `const`—change it to `let mut` so you can update it.",
  E0596:
    "Cannot borrow as mutable (`E0596`). Mark the binding `let mut` (or parameter `&mut`) before modifying it in place.",
  E0502:
    "Simultaneous read + write borrow (`E0502`). Rust forbids mutating a value while another reference is still reading it—finish reading before editing.",
  E0597:
    "Borrowed value dropped too soon (`E0597`). You returned or kept a reference to a temporary value—return an owned `String`/`Vec` instead.",
  E0277:
    "Missing trait implementation (`E0277`). This type doesn't support that operator or trait bound yet—check the required `impl` or `#[derive(...)]`.",
  E0425:
    "Name not found (`E0425`). Check spelling, or make sure the variable/parameter is in scope.",
  E0433:
    "Missing import or path (`E0433`). Add `use std::...;` at the top (e.g. `HashMap`, `Rc`, `Arc`, `Mutex`).",
  E0599:
    "Method not found (`E0599`). Check the receiver type—e.g. `Option<T>` must be unwrapped/matched before calling methods on `T`.",
  E0061:
    "Wrong number of arguments (`E0061`). Compare your call against the function signature in the Brief.",
  E0106:
    "Missing lifetime (`E0106`). Add `'a` so Rust knows which borrowed input your returned reference comes from.",
};

export function translateForSteward(diags?: RustDiagnostic[]): string | null {
  if (!diags || diags.length === 0) return null;
  const primary = diags.find((d) => d.severity === "error") ?? diags[0];
  const base =
    (primary.code && STEWARD_DICTIONARY[primary.code]) ||
    `Line ${primary.line}: ${primary.message}`;
  return primary.help ? `${base} Tip: ${primary.help}.` : base;
}

export function toCmDiagnostics(doc: Text, diags?: RustDiagnostic[]): CmDiagnostic[] {
  if (!diags || diags.length === 0) return [];
  return diags.map((d) => {
    const startLine = doc.line(Math.max(1, Math.min(d.line, doc.lines)));
    const endLine = doc.line(Math.max(1, Math.min(d.end_line, doc.lines)));
    const from = Math.min(startLine.from + Math.max(0, d.col - 1), startLine.to);
    const to = Math.max(
      from + (startLine.to > from ? 1 : 0),
      Math.min(endLine.from + Math.max(0, d.end_col - 1), endLine.to)
    );
    return {
      from,
      to,
      severity: d.severity,
      message: [d.code ? `[${d.code}] ${d.message}` : d.message, d.help]
        .filter(Boolean)
        .join("\nHelp: "),
    };
  });
}

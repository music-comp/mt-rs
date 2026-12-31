# Slice02 · Audit every chord construction route

[Arc00](../arc-plan.md) · [Ledger](ledger.md) · [Rust audit](artifacts/audit.md)

Duncan asked whether all chords actually originate in the new abstraction. Trace the direction of dependency from each musical input to the resulting tones. Distinguish selecting a generator, evaluating steps, recognising a possible generator and placing the result in register. Confirm observable disagreements with a separate client and save the remaining work before any migration.

Scope is the library and CLI at `7a8753fe`. This slice is diagnosis only. Keep general operations in [discrete-maths](../../mathematics.md), including the probe. Review the evidence before changing public behaviour.

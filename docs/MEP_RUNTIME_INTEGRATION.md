# MEP runtime integration

The `MissionHost` is the execution coordinator. It does not own device-specific behavior or mint permissions. A production host supplies five explicit boundaries:

1. **Phonecian authority:** construct `PhonecianGrantAuthority` from a trusted public-key map and `SupervisorHttpStatusClient`. The status client requires HTTPS and a least-privilege worker token. The Supervisor must be reachable; an unavailable status service fails closed.
2. **Risk policy:** implement `RiskAssessor` or populate `StaticOperationRiskTable` with locally reviewed adapter/operation pairs. Unknown pairs are rejected.
3. **Read-back and execution:** implement `EchoProvider` and `MachineAdapter` for the exact machine interface. The adapter ID and version are bound into the pointer and grant. Adapter errors are treated as uncertain outcomes; no fallback is attempted.
4. **Independent verification:** implement `IndependentVerifier` using an observer distinct from the executing node. Verification evidence and post-state digest are included in the receipt.
5. **Durability:** open `FileGrantReplayStore` and `FileReceiptSink` before calling `MissionHost::run`. The host preflights the receipt sink and reserves capacity for a maximum-sized receipt before it consumes the grant. Keep journal state on durable storage and back up receipt signing keys securely. A receipt append failure occurs after execution and must be treated as uncertain, not blindly retried.

`cargo run --bin mission-demo -- .venice-kernel-demo` exercises the same coordinator, signature verification, risk check, replay journal, and signed receipt journal with a fixed test-only demo key, an in-process fake status authority, and a no-op adapter. It changes no hardware and is not a substitute for the real Supervisor or machine adapters.

## Lifecycle and fail-closed behavior

`Pointer → Echo → Execute → Verify → Receipt` is sequential. Exact target and pre-state are checked before consuming the one-shot grant. The Supervisor is rechecked and the grant consumed immediately before the local replay barrier and execution gate. The adapter is invoked once. A verifier must be independent. A receipt is appended and fsynced before success is returned.

A crash after an adapter call but before a durable receipt can leave the external outcome uncertain. Do not automatically replay that mission. Reconcile the machine state and Supervisor grant status, then issue a fresh grant and request ID if a new mission is warranted.

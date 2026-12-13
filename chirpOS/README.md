# chirpOS

**A Venice operating-system track informed by ChirpStack GatewayOS.**

chirpOS is the hardware-facing, resource-conscious operating environment within Venice. It is not a fork of ChirpStack GatewayOS and does not assume that a LoRaWAN network server is the operating system.

## Purpose

Study and selectively reuse the practical strengths of embedded gateway distributions—hardware bring-up, radio concentrator integration, service supervision, networking, configuration, diagnostics, and safe upgrades—while keeping Venice's core small, inspectable, offline-capable, and transport-independent.

The name is inspired by ChirpStack GatewayOS. It does not imply protocol or code compatibility.

## Design rules

1. **Linux first, kernel later.** Start as a portable user-space runtime on ordinary Linux/OpenWrt-class systems. Do not claim to provide a new kernel or complete OS image until one exists.
2. **Small core, optional capabilities.** Hardware-specific drivers, radio stacks, UI, AI, and federation are adapters or services—not mandatory boot dependencies.
3. **Hardware is discovered, not assumed.** Each adapter declares identity, capabilities, resource requirements, supported transports, and compatibility. A manifest is a claim; successful initialization and runtime checks establish actual availability.
4. **Offline is a normal mode.** Local discovery, scheduling, status, and safe device operations must continue without cloud access.
5. **Bound resource use.** Every service/job has declared memory, CPU, storage, and I/O budgets. If a requirement cannot be met, defer or refuse rather than destabilize the host.
6. **Recover safely.** Persist minimal state, use append-only event records where practical, and design updates for verification and rollback.
7. **Keep interfaces auditable.** Prefer deterministic tables and compact binary wire formats for constrained links. Use human-readable manifests and diagnostics at configuration boundaries.
8. **Security is explicit.** Plaintext is acceptable only for deliberately low-risk, non-authoritative functions. Identity, privileged operations, replay protection, and federation require authenticated authorization; transport encryption is a separate decision.

## Architectural layers

- **Host layer:** Linux/OpenWrt, boot, kernel drivers, device nodes, filesystems, and network interfaces.
- **Hardware adapter layer:** radio concentrators, SDRs, LEDs, sensors, USB/serial, Ethernet, Wi-Fi, and other peripherals.
- **Venice resource layer:** hardware registry, capability/compatibility checks, memory and storage budgets, scheduler, worker lifecycle, and recovery ledger.
- **Transport layer:** LoRa/LoRaWAN integrations, Wi-Fi, Ethernet, USB, UDP, and local IPC. No single transport is required for the whole system.
- **Application layer:** local services and tools such as Canoe. Applications must not own hardware discovery or bypass resource policy.
- **Governance/federation layer:** Venice Oracle and authorization services may coordinate trust and policy, but must not be required for ordinary local operation.

## Relationship to other Venice projects

| Project | Responsibility |
|---|---|
| Venice Kernel (kernal) | Core resource runtime and operating-environment contracts |
| chirpOS | Embedded/gateway operating profile, hardware integration, and deployment research |
| RP13 / RP13E | Constrained binary communication and authenticated envelope options |
| Canoe | Local-first captive portal and user-facing local services |
| Sigma | Optional mediator for model/tool workflows; not a system dependency |
| Venice Oracle | Federated registry, assertions, and governance records |
| Oscar | Bounded local resolution and policy outcomes |

These boundaries are intentional. chirpOS should consume stable contracts rather than duplicate the responsibilities of these projects.

## Initial work sequence

1. Record target hardware classes and the actual host constraints for each.
2. Define a versioned hardware-adapter manifest and a small adapter lifecycle contract.
3. Implement read-only hardware inventory and capability reporting.
4. Add explicit resource profiles and enforceable job budgets.
5. Add supervised worker lifecycle, health reporting, and restart recovery.
6. Add radio/concentrator adapters only behind the common contract.
7. Add image/update packaging and rollback only after the runtime and hardware matrix are testable.

## Non-goals for the first milestone

- Replacing Linux or writing a kernel.
- Requiring a LoRa radio, cloud account, AI provider, database server, or central coordinator.
- Treating a detected device as authorized for privileged operations.
- Claiming compatibility with GatewayOS, OpenWrt, or a radio until verified on the relevant hardware and software versions.
- Implementing a complete LoRaWAN network server.

## Current status

**Architecture scaffold only.** This document establishes scope and boundaries; it does not claim that the runtime, adapters, scheduler, boot image, or update system have been implemented. The next implementation step is the adapter manifest and read-only hardware inventory, followed by tests that can run in CI without requiring physical hardware.

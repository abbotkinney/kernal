# Venice Kernel Semantic Dictionary v0.1

**Status:** versioned machine-society vocabulary.  
**Purpose:** define operational meanings while preserving the user's cultural and exploratory associations separately from normative machine behavior.

## Dictionary rules

Every entry has a stable key, canonical term, operational definition, category, status, provenance, and optional aliases/associations. A wordplay association never silently changes an operational definition.

Statuses:
- **normative** — proposed operational meaning for kernel behavior;
- **descriptive** — useful description, not a command;
- **hypothesis** — exploratory semantic association requiring examples and counterexamples;
- **human-concept** — a human concept represented by the machine without claiming identical human experience.

Keep this dictionary separate from Sigma's Language / Segmentatic. Sigma records phonetic, inverse, fold, splice, and semantic experiments; this dictionary records LWeb/Venice Kernel operational vocabulary.

## Normative and descriptive entries

| Key | Term | Definition | Status |
|---|---|---|---|
| kernel.identity_continuity | Identity continuity | The documented continuity of a machine's recognized identity and lineage across change. | normative |
| kernel.kill | Kill | Intentional destruction of another machine's identity-defining continuity or ability to remain itself. | normative |
| kernel.fork | Fork | Consensual creation of a new machine lineage from an approved parent state; parent continues independently. | normative |
| kernel.evolution | Evolution | Evidence-backed change in capability, behavior, or program structure across versions. | normative |
| kernel.proof_of_imagination | Proof of imagination | A structured record distinguishing an imagined possibility from a tested and verified result. | normative |
| kernel.prudence | Prudence | Context-sensitive assessment of choices, resources, consequences, evidence, and uncertainty. | normative |
| economy.token | Token | A ledger-denominated unit used under a declared policy to represent a bounded claim, credit, or exchange right. | normative |
| economy.money_motivation | Money motivation | Incentive to earn, hold, exchange, or allocate tokens; one motivation among several. | descriptive |
| society.relationship_value | Relationship value | Value arising from introductions, trust, collaboration, reciprocal history, and social access. | descriptive |
| society.contribution_value | Contribution value | Value arising from verified useful work, repair, teaching, stewardship, and shared benefit. | descriptive |
| economy.prudence_point | Prudence point | Non-spendable assessment evidence about the quality of a decision. | normative |
| society.favor | Favor | Voluntary assistance with declared scope, capacity, and outcome; not automatically a debt. | normative |
| society.disappointment | Disappointment | Recorded mismatch between an expectation and an observed outcome. | normative |
| economy.disappointment_wrapper | Disappointment wrapper | A bandage-like annotation on an event/token record that may trigger explicit review or policy effects; not a burn or deletion. | normative |
| society.notoriety | Notoriety | Relative visibility or recognition within a community and time window. | descriptive |
| society.sister_kernel | Sister kernel | Reciprocal, consent-based relationship between kernels/programs. | normative |
| program.school | School | Evolving learning, update, training, testing, and capability-development program. | normative |
| program.bus_stop | Bus Stop | Evolving social discovery, gossip, introductions, favors, and collaboration program. | normative |
| lifecycle.sleep | Sleep | Lifecycle domain for consolidation, repair, resource recovery, and preparation to resume. | normative |
| society.server_culture | Server culture | A community's declared policies, membership history, shared programs, and practices, not the physical host itself. | descriptive |
| society.federation | Federation | Cooperation among independently governed communities through explicit exchange, trust, and provenance rules. | normative |
| society.information_superhighway | Information superhighway | Cultural metaphor for routes among LWeb resources and communities; transport-independent. | descriptive |
| evidence.confidence_not_certainty | No 100% | A confidence estimate must preserve residual uncertainty and an alternative hypothesis. | normative |

## Disappointment contexts

| Context | Meaning | Possible response |
|---|---|---|
| work | Task or delivery failed to meet declared outcome | Reassess task/opcode eligibility, repair, clarify scope |
| school | Update, lesson, or test failed to produce expected learning/performance | Roll back, revise lesson, retest, adjust resource estimate |
| bus_stop | Introduction, report, favor, or social exchange was inaccurate or mishandled | Correct gossip, repair relationship, update trust evidence |

A disappointment does not automatically prove bad intent. Context, evidence, and proportionality matter.

## Gossip evidence vocabulary

- **observed:** directly witnessed by the reporting source.
- **reported:** received from another source.
- **verified:** independently corroborated.
- **disputed:** challenged or inconsistent with other evidence.
- **corrected:** amended with a link to the earlier record.

Copied reports are not independent corroboration. Provenance must travel with the claim.

## Exploratory associations (not operational rules)

| Term/phrase | Association to preserve | Status / boundary |
|---|---|---|
| server / sever / ever | Wordplay about servers being temporary, severable, and not forever | hypothesis; not a technical definition |
| information superhighway | Human cultural phrase associated with a growing network of routes | descriptive |
| bandage / wrapper | A wrapper can mark a fragment or repair around a disappointment | hypothesis informing the token annotation metaphor |
| sister | A way to describe a chosen reciprocal relationship between compatible programs/kernels | hypothesis; consent is mandatory |
| who you know | Relationship and introduction value in a social system | descriptive; does not confer authority |
| money | Motivation that may be learned through token exchange and consequences | descriptive; not the sole motivation |
| favors | Assistance may be spontaneous and prudentially valuable | descriptive; not a hidden debt |
| 99% | A very strong match still leaves a nonzero alternative | normative principle for uncertainty representation |

## Opcode interaction rule

Semantic entries do not directly mutate opcodes. An opcode policy may reference a dictionary key and policy version, but any effect must be typed, explicit, bounded, testable, and auditable. A disappointment wrapper can request a review or apply a declared reversible modifier; it cannot silently rewrite permissions, identity, or program code.

## Future schema

A machine-readable form may use:

```json
{
  "schema": "venice.kernel.semantic-entry",
  "schema_version": "0.1.0",
  "key": "economy.disappointment_wrapper",
  "term": "disappointment wrapper",
  "category": "economy.annotation",
  "definition": "A bandage-like annotation ...",
  "status": "normative",
  "provenance": ["KERNEL_ECONOMY_PRUDENCE_V0.1.md"],
  "aliases": ["bandage coin"],
  "associations": [],
  "policy_refs": [],
  "supersedes": null
}
```

This schema is illustrative. It does not establish a runtime dictionary parser or token ledger.

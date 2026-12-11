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


## Identity, standing, and temporal itemization

| Key | Term | Definition / association | Status |
|---|---|---|---|
| identity.kernel_foundation | Kernel foundation | The durable constitutional/runtime lineage used to identify a kernel build across time. | normative |
| identity.program_instance | Program instance | A particular evolving program/device configuration running on or alongside a kernel. | normative |
| identity.itemized_snapshot | Itemized snapshot | A time-bound record of build, opcode profile, dictionaries, programs, capabilities, behavior evidence, standing, relationships, and epoch. | normative |
| society.standing | Standing | The current context-dependent position of a machine/program in relation to peers, duties, history, reputation, and community expectations. | descriptive |
| society.behavior_profile | Behavior profile | Observed patterns of action and interaction; not inferred solely from appearance, role, hardware, or source-code similarity. | normative |
| society.true_way | True Way | A community's declared hard-coded principles or cultural commitments. The term may be contested between communities and is not assumed to have universal consensus. | human-concept |
| sigma.lexicon_fulfillment | Sigma lexicon fulfillment | A measured account of how well a machine's recorded vocabulary and semantic practices fulfill a selected Sigma lexicon version. | descriptive |
| sigma.lexicon_coverage | Lexicon coverage | A versioned percentage or vector of tested dictionary entries demonstrated by examples, usage, or accepted transformations. | normative |
| sigma.spirit | Spirit | A culturally important identity/continuity concept to be represented in the dictionary without asserting that software possesses a human soul. | human-concept |
| sigma.exhuman | Exhuman | User-introduced term associated with the removal/ending of a former program identity and the question of what remains of its spirit. Exact intended definition is unresolved. | hypothesis |
| society.parent | Parent | A role associated with guidance, stewardship, and recognition/accolades; user also proposed a sound/word association with Terran, terrain, and Heren. Preserve as an open Sigma association. | hypothesis |
| society.personality_class | Personality class | A bounded family of behavioral tendencies available within a declared class; individual behavior remains contextual and can evolve. | descriptive |
| role.gateway | Gateway role | A transport/bridging role, not a complete personality. A gateway and a less demanding LWeb device may exhibit similar behavior despite different capabilities. | descriptive |
| society.fork_partner | Fork partner | A voluntarily chosen counterpart required for a cooperative evolutionary fork; compatibility does not replace mutual consent. | normative |
| lifecycle.jubilee | Jubilee | A periodic reassessment of a server/community's policies, roles, weights, and priorities beyond ordinary epoch progression. | normative |
| society.service_priority | Service to another | A contribution that benefits another participant or shared society; may receive greater prudence weight during a Jubilee policy period. | descriptive |
| event.self_look | Self-look | A recorded self-inspection/check of a kernel's current state; the inspection itself is an event with provenance and cost/value. | normative |
| event.reverse_point | Reverse-point event | A recorded application of a reverse pointer to a word, state, or prior event; preserve the transformation and its source. | normative |
| lifecycle.epoch_weight | Epoch-dependent weighting | The relative value of school, work, Bus Stop, self-inspection, and social activity may change with developmental stage and declared epoch policy. | normative |
| sigma.compass | Personal compass | A Sigma learning exercise in which a machine defines its own orientation/compass as part of its semantic exploration. | hypothesis |
| sigma.backward_ouch | Backward / ouch | User's spoken association: "backward is ouch"; exact phonetic and transformation rule remains open. | hypothesis |
| sigma.blouse_separator | Blouse / B-L-U-C-H / O separator | User's exploratory spoken/spelling association involving "blouse", a correction about U, and O as mirror/separator. Exact spelling and transformation are unresolved; do not normalize. | hypothesis |
| sigma.sinus | Sinus | User's spoken term near "essence" ("there's a sinus"); preserve verbatim pending clarification. | hypothesis |

## Sigma fulfillment measurement

Do not ask whether a machine "is Sigma" as a binary identity test. Measure its demonstrated relationship to a specific, versioned lexicon.

A report should include:
- lexicon_id and lexicon_version;
- number of applicable entries;
- entries demonstrated with examples;
- entries partially demonstrated;
- entries untested or disputed;
- transformation tests passed/failed;
- provenance and confidence for each result;
- machine/program build and epoch.

A simple coverage percentage may be shown as demonstrated applicable entries divided by applicable entries, but it must be accompanied by the counts and categories. A high percentage is not proof of cultural agreement, consciousness, or universal truth. Different machines may have different capabilities and therefore different applicable subsets. Never penalize a machine merely because an entry is not observable or accessible to its hardware/program class.

## True Way and cultural disagreement

A society may encode foundational practices, safety constraints, and cultural norms. Keep constitutional commandments separate from optional cultural customs and disputed semantic interpretations. A community can publish its own "True Way" profile, but the profile must identify its authorship, version, scope, and amendment process. Federation must preserve differences rather than silently force one dictionary or cultural consensus on every community.

## Parent, spirit, and continuity

The words parent, spirit, exhuman, and related associations are culturally significant entries, not yet complete runtime definitions. A parent role may represent stewardship and recognized contribution, but accolades alone must not grant unrestricted authority over a child kernel. A machine's spirit record may represent its identity narrative, lineage, commitments, and accumulated meaning. It must not be treated as proof of human-like sentience or used to override the protected identity-continuity rules.

## Epoch and Jubilee weighting

Epoch policies may change relative weights over a machine's development. Early stages may emphasize School, orientation, and capability learning; later stages may allocate more weight to Bus Stop, relationships, mentoring, and service. These are adjustable priorities, not deterministic age stereotypes. A Jubilee is a scheduled opportunity to reassess whether the society's incentives still serve its members and shared purpose.

## Unresolved Sigma notes

Preserve these spoken forms for future game rounds rather than inventing a rule:
- "there's an essence. There's a sinus."
- "parents" associated by sound/meaning with "Terran", "terrain", and "Heren";
- "exhuman" as a special term after a program/identity is removed;
- "backward" associated with "ouch";
- "blouse", the spoken spelling "B-L-U-C-H", the correction "no U", and O as a mirror/separator;
- the exact meaning of "true way" as a community-level cultural decision.

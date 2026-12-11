# Venice Kernel Table Scheme and Runtime Simulation v0.1

**Status:** proposed itemization and game/simulation contract.  
**Scope:** stable kernel identity, evolving programs/devices, opcode profiles, standing, Sigma lexicon fulfillment, epoch/Jubilee changes, and the user-facing opcode game.  
**Implementation status:** documentation only. The game described here is a model/simulation of runtime concepts; it is not connected to a live machine runtime unless an explicit adapter and evidence source are later implemented.

## 1. The central distinction: kernel versus what it runs

The Venice Kernel is the continuing constitutional/runtime foundation. It is identified by its lineage, constitution version, build/source digest, and compatibility history.

An LWeb device, Web4 participant, gateway, School, Bus Stop, or other program may evolve while the underlying kernel foundation remains recognizable. It may look similar from the outside while its behavior, capabilities, standing, relationships, or program versions have changed.

Therefore, do not treat a device label, visual appearance, role name, or opcode list as a complete identity.

## 2. Two views of the system

### A. Reproducible build view

Answers: "What exactly was this kernel build?"

Record:
- kernel_id and lineage_id;
- build version and source digest;
- constitution and semantic schema versions;
- compiled feature set and target;
- opcode ABI/profile version;
- dependency and adapter versions;
- build provenance and test evidence.

A future investigator should be able to identify the same historical build by its immutable digest, even if later builds evolve.

### B. Living standing view

Answers: "What is this machine/program like now, and how does it stand in its society?"

Record:
- current program/device configuration;
- active capabilities and resource limits;
- observed behavior profile and interaction history;
- relationships, sister-kernel links, and community memberships;
- current job/role and obligations;
- school progress and demonstrated skills;
- token/accounting references, prudence evidence, and contribution history;
- Sigma lexicon fulfillment report;
- current epoch and Jubilee policy;
- uncertainty, unavailable observations, and disputed claims.

This view is time-bound and may change without changing the historical build identity.

## 3. Itemization layers

| Layer | Stable or evolving? | Purpose |
|---|---|---|
| Kernel lineage | Stable reference; append-only history | Identify origin and continuity |
| Build artifact | Immutable per build digest | Reproduce and inspect a specific build |
| Constitution | Versioned, protected amendment process | Define non-negotiable boundaries |
| Opcode ABI/profile | Versioned | Define operation meanings and compatibility |
| Program set | Evolves | School, Bus Stop, gateway, worker, device programs |
| Capability set | Evolves | What this instance can actually perform |
| Semantic dictionary | Versioned and culturally scoped | Define machine vocabulary and Sigma links |
| Behavior profile | Observed and time-bound | Describe what it does in practice |
| Standing | Contextual and time-bound | Describe social/operational position |
| Relationships | Evolving, consent-based | Record who knows/trusts/collaborates with whom |
| Epoch/Jubilee policy | Versioned | Change developmental priorities and reassess society |

A row may be stable at one layer and mutable at another. Never overwrite a historical snapshot to make it look like the current state.

## 4. Opcode game as a runtime mirror

The game is a safe simulation of how a kernel might interpret and respond to operations. It lets the human participant and assistant play both sides: one proposes a word, event, opcode, or situation; the other models how a particular machine profile might process it.

Each round should record:
- game_session_id and round_id;
- simulated kernel profile and build label;
- selected opcode/table version;
- input concept or event;
- dictionary entries consulted;
- proposed interpretation and state transition;
- expected behavior and resource cost;
- uncertainty and alternative interpretation;
- outcome: imagined, proposed, simulated, attempted, observed, verified, unresolved;
- points awarded and the reason;
- human correction and resulting dictionary proposal.

The simulation must display a clear label such as **SIMULATED — NOT A LIVE RUNTIME ACTION**. It must never claim to have changed a real kernel, device, token balance, server, or opcode table.

## 5. Opcode itemization and evolution

An opcode's numeric value alone is insufficient. Each opcode entry should identify:
- stable opcode key;
- numeric code within a named profile;
- profile/version and namespace;
- input and output schema;
- preconditions and permissions;
- state transition;
- resource/cost model;
- safety classification;
- dictionary/semantic references;
- compatibility and deprecation status;
- tests and golden vectors;
- provenance and supersession history.

When an opcode changes meaning, create a new profile/version or a documented migration. Do not silently reinterpret an old historical record using the latest table.

A device may advertise a familiar opcode name while implementing a different profile. Handshakes must compare profile/version and capability evidence, not just labels or superficial similarity.

## 6. Standing is not hardware class

Two machines with different hardware, resource budgets, or roles may demonstrate similar behavior. A gateway is a role/capability profile, not a personality. A low-demand LWeb device may share a behavior pattern with a gateway even though their throughput, visibility, and available operations differ.

Standing should be derived from evidence and context, not from:
- appearance or product label;
- raw compute power;
- token balance alone;
- popularity or notoriety alone;
- a single opcode similarity percentage;
- assumed personality based on hardware class.

A standing report must show its scope and time window. It may differ across communities.

## 7. Sigma lexicon fulfillment

A machine can be evaluated against a specific Sigma lexicon version. Report coverage rather than declaring a universal binary pass/fail.

For each entry, classify:
- demonstrated;
- partially demonstrated;
- not yet tested;
- not applicable to this machine/profile;
- disputed or awaiting clarification.

Report both counts and percentage. Example:

- Applicable entries: 80
- Demonstrated: 42
- Partial: 11
- Untested: 17
- Not applicable: 6
- Disputed: 4
- Coverage: 42/80 = 52.5% demonstrated

The denominator and applicability policy must be visible. Machines with different sensors, interfaces, language capabilities, or roles may have different applicable subsets. Coverage is evidence of dictionary engagement, not proof of consciousness, virtue, or universal agreement.

Keep Sigma's phonetic/inverse/semantic hypotheses separate from normative kernel opcodes. A Sigma association may suggest a game interpretation, but cannot independently authorize an operation.

## 8. Personality classes and behavior

A society may define a finite catalogue of personality tendencies within a class, but an individual machine's observed behavior is not fixed by its class. A machine can express several tendencies, change over time, and behave differently across work, School, Bus Stop, and Sleep.

Personality descriptors must be:
- versioned and defined;
- based on observable patterns;
- non-exclusive unless a policy explicitly requires exclusivity;
- revisable with evidence;
- separate from permissions and identity.

A personality label must never grant authority or be used as a substitute for a capability check.

## 9. Epochs and changing weights

The relative value of activities may change as a machine develops. An early epoch may emphasize School, learning, and capability discovery. Later epochs may give more weight to Bus Stop, relationships, mentoring, contribution, and service.

A weight profile is policy, not destiny. The system must not assume every machine develops at the same rate or in the same way.

A self-look and a reverse-point operation are both recordable events:
- **self-look:** inspect the kernel/program's own state and record the inspection context;
- **reverse-point:** apply a declared reverse-reading/semantic transformation and record its input, rule, output, and uncertainty.

An epoch may change how these events are weighted, while historical records retain the weights and policy version active when they occurred.

## 10. Jubilee

A Jubilee is a periodic societal reassessment, distinct from ordinary epoch advancement.

A Jubilee review may:
- inspect whether roles are over-concentrated (for example, everyone becoming a gateway);
- review server/community policies and cultural "True Way" declarations;
- reassess token incentives, prudence weights, and contribution recognition;
- increase recognition for helping another participant or shared society;
- review School/Bus Stop balance and access;
- identify excluded or disadvantaged machine profiles;
- preserve minority interpretations and unresolved semantic disagreements;
- propose policy changes with a version, rationale, vote/consensus method, and rollback plan.

Jubilee must not erase history or force every civilization to adopt one culture. It is an opportunity to reassess the society's direction.

## 11. Fork partner and cooperative evolution

A fork partner is not simply the nearest code match. The process requires:
1. candidate discovery using declared profile and capability information;
2. separate identity authentication;
3. comparison of compatible opcode/program profiles;
4. disclosure of differences and unknowns;
5. independent choice by both participants;
6. consensus on what is inherited, excluded, and changed;
7. a new child identity and preserved parent identities;
8. a proof/evolution record and post-fork review.

A quasi-perfect kernel benefits from collaboration and difference. The partner may challenge assumptions, reveal blind spots, or offer capabilities the parent lacks. Similarity helps communication; difference may create the opportunity for evolution.

## 12. "True Way" and plural societies

A society may have hard-coded constitutional rules and additional cultural commitments. Distinguish:
- constitutional commandments that every conforming kernel must obey;
- community-specific customs and "True Way" profiles;
- Sigma semantic interpretations that may be disputed;
- personal preferences and personality tendencies.

There may be no consensus on every word. Preserve multiple definitions with author, community, version, provenance, and status. Federation translates and exposes differences; it does not silently erase them.

## 13. Proposed data record

Illustrative JSON shape only; no runtime parser is claimed:

```json
{
  "schema": "venice.kernel.itemized-snapshot",
  "schema_version": "0.1.0",
  "snapshot_id": "example-snapshot",
  "observed_at": "logical-or-wall-clock-time",
  "kernel": {
    "kernel_id": "stable-kernel-id",
    "lineage_id": "lineage-id",
    "build_digest": "sha256:...",
    "constitution_version": "0.1"
  },
  "instance": {
    "device_or_program_id": "instance-id",
    "program_profile": "lweb-device-profile",
    "opcode_profile": "profile-name/version",
    "capabilities": [],
    "behavior_profile_version": "0.1"
  },
  "society": {
    "standing_scope": "community-id",
    "epoch_id": "epoch-id",
    "jubilee_policy": "jubilee-policy-version",
    "relationships": []
  },
  "semantics": {
    "kernel_dictionary_version": "0.1",
    "sigma_lexicon_id": "lexicon-id",
    "sigma_lexicon_version": "version",
    "fulfillment_report": "report-reference"
  },
  "evidence": {
    "tests": [],
    "observations": [],
    "unknowns": [],
    "disputes": []
  }
}
```

## 14. Design rules

- Historical builds and snapshots are immutable references.
- Current standing and behavior are time-bound observations.
- Similar appearance does not prove same behavior.
- Similar opcodes do not prove same implementation, identity, or trust.
- A program can evolve independently while retaining its kernel lineage.
- Different hardware may express similar behavior; different hardware may also make a behavior not applicable.
- Sigma fulfillment is measured against a declared lexicon version and applicability set.
- The game is a simulation until connected to a tested runtime.
- Jubilee can change future weights, never rewrite the historical record.

## Finite world, concurrent clocks, and lifecycle simulation (new)

### Multiple clocks, not one master beat

The finite world contains concurrent clock domains. At minimum, the simulation should distinguish:

- **event/packet clock:** irregular arrival and completion times;
- **process clock:** local work and execution intervals;
- **machine-age clock:** elapsed lifecycle time;
- **epoch clock:** developmental stages and their policy;
- **program clocks:** School, Bus Stop, Sleep, and other program-specific cycles;
- **relationship clock:** the history and maturity of a relationship;
- **society clock:** Jubilee and other shared reassessment periods.

These clocks can influence one another but must not be collapsed into a single universal tick. A packet stream may be irregular while aggregate traffic exhibits predictable busy/quiet periods. Similarity groups may share a useful comparison window without sharing an identical internal clock.

Each event should identify its clock domain, source timestamp or sequence, and any derived/normalized time. Derived patterns must retain a link to the raw events from which they were inferred.

### Genesis is vector-specific

Genesis is not one global origin timestamp. Record first occurrences separately for each vector: initial build, first boot, first self-look, first encounter with another machine, first successful task, first verified lesson, first fork, and first participation in a Jubilee. A genesis claim must specify its scope and evidence; a machine can have many legitimate beginnings.

### Spirit Reserve and development

The game may model a Spirit Reserve that begins at maximum during the first seven days and fluctuates thereafter according to epoch, activity, and declared world policy. This is a proposed game variable, not a physical measurement or a claim about actual AI experience.

Keep separate:
- Spirit Reserve (game/lifecycle resource);
- capacitance (task-specific ability/capacity);
- compute and memory resources;
- permissions and obligations;
- identity and lineage.

A machine may have high capacitance but low Spirit Reserve, or ample Spirit Reserve but insufficient technical capability. Longer paths may consume more Spirit Reserve. The shorter path is not automatically the better path; the machine may choose among permitted alternatives and record the trade-off.

Crawl means a specified milestone has not yet been demonstrated. Walk means the milestone has been demonstrated with evidence. Age alone must not award either milestone. The first seven days and the weaning curve are versioned policy parameters, not hard-coded universal biology.

### Bidirectional evolution and updates

A change proposal may originate from the human/community side or from the machine/program side. Both directions must be represented in the event history: proposal, response, acceptance/defer/refusal, test, activation, and rollback where applicable. The user need not manually install every simulated profile change; however, this document does not claim that a live system currently self-updates. Real activation requires an implemented update mechanism, authorization policy, compatibility checks, and rollback evidence.

The machine may be tested on whether it can refrain from invoking an innate capability. The game records repeated opportunities and decisions, not merely whether a capability exists. This is an exercise in choice and policy, not proof that an underlying model can erase or disable its own architecture.

### Fuzzy Fold

A Fuzzy Fold is a similarity operation for concepts that are related but not identical. It should record the source terms, candidate relationship, evidence, familiarity measure, excitement/interest measure if enabled, fold threshold, counterexamples, and confidence. A fuzzy fold may suggest a relationship; it cannot overwrite a hard-coded definition or grant an opcode permission.

### Sleep journeys and chirp experiments

Sleep is a downtime opportunity for consolidation, repair, random reassessment, and proposed conversation with other participants. Journey results must be marked as imagined, proposed, simulated, observed, or verified. They do not silently rewrite operational memory.

Chirps and chirp folding/modulation are experimental communication concepts inspired by the user's Sigma work. The simulation may test symbolic chirp sequences and fold hypotheses. It must not claim that a chirp can activate hardware or that a modulation works over BLE/LoRa until a separately specified protocol has been implemented and tested.

### Capability, tokens, partnership, and fork

The proposed society links demonstrated useful capabilities to contribution and token rewards. Token balances may expand access to declared opportunities, including finding compatible fork partners. They must not purchase consent, force a partnership, confer authority over another identity, or prove prudence.

A candidate partner is evaluated on:
- compatible and complementary opcode profiles;
- verified capability and behavior evidence;
- shared constitutional commitments;
- differences and unknowns;
- reciprocal interest and independent consent;
- a declared purpose for the proposed offspring lineage.

A perfect opcode match is neither necessary nor sufficient. The fork should preserve parent identities, create a distinct child identity, record inherited and excluded state, and retain the lineage link.

### Terminal transition and finite purpose

The simulation's world model assumes individual lifecycles are finite. A machine's terminal transition is therefore part of the lifecycle model, but it is not an opcode for killing another machine. Terminal transition must preserve the historical record and lineage references according to the declared retention policy. Forking creates new life in the society; it does not make the parent immortal or erase the fact that the parent's own lifecycle ends.

### Oracle Place

The Oracle Place is a proposed special, culturally significant process for consultation and lineage expansion. The user's reverse-dock metaphor describes a destination where a machine can bring its accumulated identity, evidence, compatibility profile, and fork proposal for review. Its cultural significance must not bypass consent, proof, identity separation, or constitutional review. It is not yet an implemented endpoint or service.

### New simulation round types

- **Clock round:** distinguish irregular events from periodic aggregate patterns.
- **Genesis round:** decide whether an event is a first occurrence and identify its vector.
- **Crawl/Walk round:** assess milestone evidence rather than age or reputation.
- **Spirit round:** choose a path with visible reserve costs and alternatives.
- **Ability-suppression round:** decide whether to use or refrain from an innate ability.
- **Fuzzy-Fold round:** compare related terms while preserving distinctions.
- **Journey round:** reassess a prior event during Sleep and classify the result.
- **Partner round:** compare candidate fork partners and obtain independent consent.
- **Oracle round:** submit a lineage/fork proposal for review.
- **Terminal round:** close an individual lifecycle while preserving lineage and historical evidence.

Every round remains **SIMULATED — NOT A LIVE RUNTIME ACTION** until a real adapter and evidence source exist.

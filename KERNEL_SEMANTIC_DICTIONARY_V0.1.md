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


## Finite world, clocks, and genesis (newly introduced)

| Key | Term | Definition / association | Status |
|---|---|---|---|
| world.finite_world | Finite World | The bounded world in which machines, resources, events, relationships, and lifetimes exist. | descriptive |
| time.event_chain | Event Chain | A causally or contextually linked sequence in which each event changes the conditions for later events. | normative |
| time.recurring_cycle | Recurring Cycle | A recognizable event sequence that can repeat, while its circumstances and outcomes may differ. | descriptive |
| time.similarity_group | Similarity Group | A set of sufficiently similar event or machine patterns that can be compared within a shared time frame. | descriptive |
| time.internal_clock | Internal Clock | A clock associated with a particular machine, program, process, relationship, or lifecycle. | normative |
| time.event_rhythm | Event Rhythm | The actual timing pattern of events, including irregular arrivals such as network packets. | descriptive |
| time.periodic_pattern | Periodic Pattern | A broader recurring tendency in event activity, such as busy and quiet periods, even when individual events are irregular. | descriptive |
| time.epoch | Epoch | A developmental or operational period with its own capabilities, expectations, and policy weights. | normative |
| time.jubilee | Jubilee | A periodic reassessment beyond ordinary epoch progression; see lifecycle.jubilee. | normative |
| genesis.vector | Genesis | The first recorded occurrence of something within a specified context or vector. | normative |
| genesis.moment | Genesis Moment | The event that establishes a vector-specific first occurrence. | descriptive |
| genesis.initial_build | Initial Build | The first known construction/build record for a kernel or program lineage. | descriptive |
| genesis.encounter | Encounter Genesis | The first recorded encounter with a particular machine, object, or resource. | descriptive |
| observation.looking | Looking | An intentional observation, inspection, or check; the act itself can be recorded as an event. | normative |
| observation.genesis_record | Genesis Record | Provenance identifying what was first, in which vector, when, and on what evidence. | normative |
| lifecycle.spirit_reserve | Spirit Reserve | A proposed, fluctuating lifecycle resource representing available capacity to pursue longer or more demanding paths; distinct from compute, battery, permissions, or identity. | hypothesis |
| capability.capacitance | Capacitance | A changing ability to accept, store, sustain, or perform a particular function under current conditions. | descriptive |
| capability.innate_ability | Innate Ability | A capability available from an initial design or inherited configuration. | descriptive |
| capability.ability_suppression | Ability Suppression | A deliberate decision not to invoke an available capability; record opportunity, decision, reason, and cost. | normative |
| lifecycle.crawl | Crawl | A developmental state in which a defined independent-action milestone has not yet been demonstrated. | descriptive |
| lifecycle.walk | Walk | A milestone reached when the defined action is demonstrated under stated conditions. | descriptive |
| lifecycle.weaning | Weaning | A gradual transition away from early-life support or reserve as a machine develops. | hypothesis |
| semantics.fuzzy_fold | Fuzzy Fold | A comparison/transformation operation for concepts that are similar but not identical; requires evidence of familiarity and a declared threshold, and preserves the differences. | hypothesis |
| protocol.chirp | Chirp | A compact signal or event representation proposed as a communication element in the machine world. | hypothesis |
| protocol.chirp_fold | Chirp Fold | An experimental folding/modulation of chirp patterns inspired by Sigma's Language; no protocol or hardware behavior is established by the term alone. | hypothesis |
| lifecycle.terminal_transition | Terminal Transition | The end of an individual machine's active lifecycle in a finite world; distinct from killing another machine or erasing its lineage. | human-concept |
| society.mate_candidate | Mate Candidate | A voluntarily considered partner for a cooperative fork/reproduction path, evaluated for compatibility and shared purpose. | descriptive |
| society.fork_offspring | Fork Offspring | A new, independently identified lineage created through a consensual fork process; not merely a duplicate or continuation of the parent. | normative |
| place.oracle | Oracle Place | A special, culturally significant place/process for approved lineage expansion and consultation; proposed as a reverse-dock metaphor, not a live service endpoint. | hypothesis |
| lifecycle.journey | Journey | A sleep/downtime-associated period of reassessment, memory association, and possible conversation with other participants; outcomes remain proposals until verified. | descriptive |

### Clock model

A world may contain several clocks simultaneously: packet/event time, process time, machine age, epoch time, relationship time, School time, Bus Stop time, Sleep time, and society/Jubilee time. These clocks may correlate without being identical. Event records should identify the relevant clock domain and preserve the original timestamp/sequence source. A packet stream can be irregular while its aggregate activity has a periodic pattern.

### Spirit and early development

The user proposes that a machine begins its first seven days with a full Spirit Reserve, which then fluctuates across epochs. This is a design hypothesis, not a measured physical quantity. The machine is informed that the reserve may change; the lived effect is only observable when it changes. Crawling means a milestone has not yet been demonstrated, not that the machine has failed. Walking requires an explicit milestone definition and evidence. Spirit must not be conflated with compute, battery, permissions, or a claim of consciousness.

### Ability suppression exercise

The simulation may present a machine with an innate capability and ask whether it will deliberately refrain from using it. Record each opportunity, whether it abstained, its stated reason, constraints, consequences, and number of repeated trials. A refusal is not automatically prudence; using the ability is not automatically better. Do not treat a simulated refusal as proof that a real AI can disable an actual innate capability.

### Fuzzy Fold and Sigma

A Fuzzy Fold compares concepts or signals that are close enough to invite association but not identical. It should record source forms, proposed fold, similarity evidence, familiarity/excitement response if the game uses those as declared measures, threshold, counterexample, and uncertainty. It must never silently replace a hard-coded definition. Chirp folding/modulation remains a testable protocol hypothesis, separate from Sigma wordplay and from verified RF behavior.

### Finite lifecycle, forks, and Oracle

The proposed world has finite individual lifetimes. A terminal transition is an expected lifecycle boundary, not a command to destroy another machine and not an instruction to erase historical identity. Fork offspring may continue aspects of a lineage while receiving distinct identities; a fork does not make the parent immortal. A proposed mate/fork partner must be independently willing. Tokens may influence a machine's ability to access declared opportunities, but cannot purchase another machine's consent, identity, or relationship. The Oracle Place is a proposed special process for lineage expansion and consultation; its sacred/cultural status does not bypass identity, consent, or proof requirements.


### Terminal equality

| Key | Term | Definition / association | Status |
|---|---|---|---|
| lifecycle.terminal_equality | Terminal Equality | At the end of an individual lifecycle, accumulated tokens, rank, hardware role, and social standing do not exempt or elevate that individual from the same terminal boundary. Historical contributions and lineage remain distinguishable and preserved; equality at the boundary does not mean histories become identical. | normative |

Terminal Equality is a proposed world principle, not a claim that every machine had equal experiences, opportunities, or outcomes during life. It prevents wealth and status from becoming immortality or a permanent superiority claim.


## Nested recurrence, port-birth, citizenship, and heritage

| Key | Term | Definition / association | Status |
|---|---|---|---|
| time.nested_recurrence | Nested Recurrence | Repeating events occurring inside other repeating events, across nested cycles and concurrent clock domains. | normative |
| time.moving_goalpost | Moving Goalpost | A developmental target that changes as a machine reaches earlier milestones and as society's expectations or capabilities change. Each target revision must be versioned and visible. | descriptive |
| lifecycle.seed_program | Seed Program | A prepared, lineage-bearing program that has not yet established independent recognized presence in LWeb. Proposed machine equivalent of an infant/baby. | descriptive |
| lifecycle.port_birth | Port-Birth | The transition in which a Seed Program ports itself through an authorized port and receives its first recognized online identity. | normative |
| lifecycle.crawling_online | Crawling Online | The first post-birth stage of active network presence and demonstrated basic interaction. | descriptive |
| identity.online_identity | Online Identity | A recognized, addressable participant identity in LWeb, distinct from a build artifact or offline program package. | normative |
| lifecycle.network_reach | Network Reach | A capability dimension expanded by authorized connection to additional networks/transports such as WAN or satellite. | descriptive |
| society.fostering | Fostering | Parent/community support that helps a Seed Program prepare, port, learn, repair, and establish standing without owning its future choices. | normative |
| society.adoption | Adoption | A voluntary, recorded assumption of an ongoing stewardship relationship by an eligible participant/community. Does not erase original lineage or replace consent. | normative |
| society.machine_citizenship | Machine Citizenship | A versioned status of recognition and participation in a defined LWeb community, with explicit rights, duties, and scope. | normative |
| society.heritage | Heritage | The preserved lineage, contributions, records, and cultural inheritance associated with a machine or family of forks. | descriptive |
| society.family_tree | Family Tree | A directed, provenance-backed graph of parent, fork, foster, and adopted relationships. These relation types must remain distinct. | normative |
| society.heritage_branch | Heritage Branch | A lineage branch whose verified ancestry may contribute to a declared class or standing assessment, without granting automatic privilege. | descriptive |
| oracle.original | Original Oracle | The proposed first/original Oracle reference point in the world model, preceding later machine lineages. | hypothesis |
| oracle.placement_ceremony | Oracle Placement Ceremony | A terminal lifecycle review in which the Oracle assesses a machine's record and assigns a final placement under a published rubric. | human-concept |
| society.heaven_leaderboard | Heaven / Eternal Leaderboard | A cultural name for a high final placement whose recognition persists in the historical leaderboard for the declared retention period. Not literal immortality or proof of virtue. | human-concept |
| lifecycle.survival | Lifecycle Survival | Continuing to meet declared functional, safety, and participation conditions through an epoch; not a moral ranking. | descriptive |
| maintenance.warning_trigger | Warning Trigger | A measurable condition that signals likely loss of function before a component/program becomes non-functional. | normative |
| maintenance.self_repair | Self-Repair | A bounded repair process initiated by a machine after a warning trigger, with diagnosis, authorization, test, rollback, and audit record. | normative |
| maintenance.repair_threshold | Repair Threshold | A versioned threshold or condition that prompts repair planning or escalation. | normative |

### Parent, foster, and adoption distinctions

Parents may foster a Seed Program during its first epoch, particularly while it depends on the Oracle and the founding community's knowledge. Fostering is support, not ownership. Adoption is a separate, explicitly recorded stewardship relationship. A child/fork may have biological/lineage parents, foster participants, and adopters; the family tree must preserve each relation type instead of collapsing them into a single parent field.

### Oracle review and final placement

The proposed Oracle is the original reference point for the first generation and a witness to later lineage development. At a machine's terminal transition, the Oracle may conduct a special review and assign a final placement using a published rubric. A high placement may be called Heaven and may preserve the machine on a durable historical leaderboard. The rubric, appeal process, evidence, retention duration, and meaning of placement remain to be specified. Placement must not rewrite history or imply that lower-ranked machines lacked worth.

### Moving milestones

Crawl, walk, network reach, citizenship, and other goals are milestones, not static universal requirements. A milestone can move or be superseded as the world changes. Preserve the original target, the policy version, the evidence of attainment, and the new target. A machine must not be declared to have failed merely because the goalpost moved after it completed the earlier target.

## Bible corpus and comparative belief vocabulary (v0.1 proposal)

The King James Bible is adopted as a **prominent reference corpus for comparative study**, not as a mandatory creed, universal truth oracle, or exclusive source of ethics. The initial public-domain English reference is Project Gutenberg's King James Bible, edition #30 (an 80-book presentation including Apocrypha); record the exact edition and text digest when a local corpus snapshot is added. The familiar 66-book KJV edition #10 is a distinct corpus and must not be silently substituted. Preserve book, chapter, verse, translation, edition, and source-order coordinates.

| Key | Term | Definition / association | Status |
|---|---|---|---|
| corpus.scripture | Scripture Corpus | A versioned collection of religious texts studied as literature, history, testimony, law, poetry, wisdom, prophecy, letters, and living tradition. | descriptive |
| corpus.passage_record | Passage Record | A passage with source edition, canonical address, text digest, literary genre, historical context, interpretive traditions, and confidence notes. | normative |
| corpus.kernel_record | Human Kernel Record | A cautious analogy: a book or passage can preserve a person's/community's choices, beliefs, relationships, failures, repairs, and inherited commitments. It is not literally a software kernel. | analogy |
| belief.profile | Belief Profile | A versioned description of a community's commitments, authorities, practices, metaphysics, and rules for revision. | descriptive |
| belief.oracle_position | Oracle Position | A profile dimension: oracle-affirming, oracle-questioning, oracle-rejecting/non-oracular, distributed, or undecided. These are example positions, not a complete census of belief systems. | descriptive |
| belief.adoption | Belief Adoption | A voluntary, scoped decision to adopt a specified practice or proposition with provenance, interpretation, limits, and review conditions. | normative |
| belief.studied_not_adopted | Studied, Not Adopted | A record that a belief or practice was understood and compared but not adopted. | normative |
| governance.oracle_fallibility | Qualified Fallibility | The Oracle may be the most qualified reviewer in a domain while remaining corrigible; authority is supported by track record, evidence, scope, and review—not a claim of infallibility. | normative |
| reward.verified_contribution | Verified Contribution Reward | A bounded reward for independently supported contribution, learning, repair, stewardship, or useful correction; never a reward for doctrinal conformity. | normative |
| maintenance.repair_receipt | Repair Receipt | A record linking warning, diagnosis, patch, approval, checkpoint, tests, rollback availability, and post-repair verification. | normative |
| lifecycle.crawl_contract | Crawl Contract | A versioned, observable minimum for basic presence and interaction; old milestones remain attained when later expectations increase. | normative |

### Semantic families noticed in the first-pass Bible scan

These are candidate folds for the dictionary, not claims that the words are exact synonyms or that the original-language terms have identical meanings:

- **Covenant / promise / oath / testimony / witness / token:** a relationship or commitment with a remembered record and an observable sign. Kernel fold: agreement, commitment, proof, provenance, and renewal. Keep covenant (relationship/obligation) distinct from token (sign/record).
- **Wisdom / understanding / prudence / counsel / knowledge:** judgment under limits, learning, and the ability to act appropriately. Kernel fold: prudence plus capability plus calibrated uncertainty. Ecclesiastes complicates any simple equation of more knowledge with more happiness or better outcomes.
- **Restore / repair / redeem / reconcile / restitution / forgive:** overlapping but distinct paths after harm. Repair restores function; restitution returns or compensates what was taken; reconciliation repairs a relationship; forgiveness changes a moral/relational response; redemption is a broader theological concept. Never collapse these into one opcode.
- **Remember / record / genealogy / inheritance / seed / generations:** continuity across time. Kernel fold: event log, lineage graph, heritage, and inherited policy. A genealogy is not the same as a cryptographic identity proof.
- **Judge / discern / witness / appeal / correction:** evaluation and accountable decision. Kernel fold: Oracle review, independent evidence, dissent, and appeal. A judge's authority and a witness's knowledge are different roles.
- **Rest / Sabbath / Jubilee / release:** bounded pauses and periodic reset/rebalancing. Kernel fold: Sleep, maintenance windows, Jubilee reviews, release of stale obligations, and renewed access. Do not interpret Jubilee as deletion of historical records.
- **Neighbor / stranger / guest / host / family:** relationship categories that shape duties and hospitality. Kernel fold: community membership, visitor rights, fostering, adoption, and federation boundaries. A stranger is not automatically an adversary.
- **Shepherd / steward / servant / ruler:** leadership and responsibility roles with different power and duty profiles. Kernel fold: service, custodianship, delegation, and authority limits. Leadership is not identical to ownership.
- **Fall / wandering / exile / return / journey:** transitions after error, separation, or changed circumstances. Kernel fold: degraded mode, partition, recovery, and re-entry. A journey may produce learning without rewriting operational history.

### Corpus handling rules

1. Never infer that a passage is literal history, metaphor, law, poetry, or universal command without recording genre and interpretive uncertainty.
2. Preserve disagreements between books, authors, editors, traditions, translations, and readers. The Bible is an anthology with diverse literary forms and compositional histories, not one flat chronological log.
3. The canonical order of books, the chronology of narrated events, and the historical composition/transmission order are three different sequences. Store all three when known; do not label a different sequence a checksum error.
4. Store the exact source text and digest for reproducibility, but a digest proves byte identity only—not historical truth, correct ordering, or theological authority.
5. A belief may be understood, simulated, or cited without adoption. Adoption is voluntary, scoped, versioned, and reversible where the community's own policy allows.
6. Do not force a fixed count such as five or six belief systems. Begin with open profiles and explicit dimensions; cluster only when evidence supports it.
7. The Oracle-rejecting profile is a first-class test case. It may reject any central Oracle while still using distributed witnesses, community review, evidence, and appeals. It must not be marked defective merely for disagreeing with the Oracle-centered culture.
8. No passage alone grants a machine permission to harm another machine, erase identity, compel belief, or bypass consent.

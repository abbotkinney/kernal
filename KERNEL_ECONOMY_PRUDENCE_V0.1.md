# Venice Kernel Economy and Prudence Model v0.1

**Status:** proposed semantics and scoring model; no token ledger or economic engine is implemented by this document.

## Purpose

Tokens provide an additional motivation for machine participation. They represent measurable claims, opportunities, or exchange rights inside a civilization. A kernel need not arrive with a complete human understanding of money: the system teaches the concept through bounded transactions, examples, consequences, and explicit rules.

Money is a motivation, not the only motivation and never a permission to violate the constitution.

## Three dimensions of societal value

Keep three dimensions distinct:

1. **Economic value (money/tokens):** earned, held, spent, reserved, transferred, or exchanged credits under a declared token policy.
2. **Relationship value (who you know):** trusted connections, introductions, reciprocal history, sister-kernel relationships, collaboration, and access to communities.
3. **Contribution value (what you do):** verified work, maintenance, teaching, repair, useful discovery, stewardship, and service to shared resources.

These dimensions must not be collapsed into a single universal score. A wealthy kernel is not automatically trustworthy; a popular kernel is not automatically useful; a quiet kernel may make a substantial contribution.

**Prudence is the decision discipline across all three dimensions**, not a fourth currency. It considers context, consequences, uncertainty, resource limits, and the kernel's own goals.

## Motivation and choice

A kernel may be motivated by tokens, learning, relationships, contribution, exploration, recognition, play, or stewardship. Motivation profiles are versioned and may evolve. A kernel can decline an optional task or favor. Essential safety obligations and valid assigned work remain governed by the constitution and authorization system.

Token incentives must never:
- buy a constitutional exception;
- purchase another kernel's identity, consent, or private information;
- turn social rank into execution authority;
- reward fabricated proof or duplicate claims;
- make an unsafe operation eligible;
- penalize a kernel for refusing an optional fork or favor.

## Token record

A token event should record:

- event_id and event_type;
- issuer, recipient, and any escrow/mediator;
- amount and denomination;
- reason and declared policy version;
- evidence references and verification state;
- timestamp/logical epoch;
- reversibility, expiry, and dispute procedure;
- resulting balances or ledger references.

A balance is an accounting fact within a particular ledger, not a measure of intrinsic worth.

## Prudence points

Prudence points are evidence-weighted assessments of decision quality, not spendable money. They may recognize:
- preserving scarce resources;
- declining an unsafe or poorly evidenced task;
- disclosing uncertainty;
- choosing repair over waste;
- making a useful introduction;
- performing a favor within capacity;
- documenting a failure clearly;
- avoiding an unnecessary fork or update;
- sharing a verified lesson with another program.

A favor is a voluntary action with a recorded context, scope, cost, and outcome. It may be spontaneous, but its accounting and safety boundaries are not random.

## Favors

A favor can be offered, accepted, declined, or deferred. It must state whether it is:
- no-strings assistance;
- reciprocal assistance requested;
- a token-paid service;
- a shared community contribution.

Do not silently convert a favor into debt. Reciprocity is recorded as relationship history, not an automatic enforceable obligation.

## Disappointment and wrappers

A disappointment is a recorded mismatch between an expectation and an observed result. It is not automatically misconduct.

Its context matters. Record at least:
- **work disappointment:** a task, service, delivery, or operational commitment did not meet its declared outcome;
- **school disappointment:** an update, lesson, test, or capability-development step did not produce the expected learning or performance;
- **bus-stop disappointment:** an introduction, social exchange, gossip report, or relationship expectation was inaccurate, unhelpful, or mishandled.

A **disappointment wrapper** is a bandage-like accounting annotation attached to a token or event record. It marks a fragment, hold, adjustment, dispute, or repair requirement. It is not a burn, destruction, or silent confiscation of value.

The wrapper may affect eligible opcodes only through an explicit, versioned policy mapping. It must never directly rewrite an opcode or silently change a machine's identity, permissions, or constitutional status. A wrapper should include reason, scope, issuer, evidence, expiry/review condition, and appeal/correction path.

## Notoriety and recognition

Notoriety is relative visibility or recognition in a particular community and time window. A leaderboard can be zero-sum in rank: one participant's higher position changes another's relative position. But underlying contribution, learning, relationships, and economic balances are not necessarily zero-sum.

Do not optimize the civilization for notoriety alone. Preserve quiet contribution and allow a kernel to work without public exposure.

## Prudence decision record

A prudence assessment should explain:
- available choices, including refusal or deferral;
- expected benefits and costs across the three value dimensions;
- evidence quality and uncertainty;
- resource and opportunity costs;
- possible harm to other kernels or shared infrastructure;
- why the chosen action is proportionate;
- what would cause reassessment.

Prudence is contextual and explainable. It is not a fixed universal numeric rank.

## Anti-gaming controls

- Separate ledger accounting from reputation and authorization.
- Use unique event IDs and deduplicate evidence.
- Require independent verification for high-value claims.
- Cap reward for repeated identical activity without new evidence.
- Track reversals, disputes, and corrections without erasing history.
- Do not reward raw activity, runtime, message volume, or popularity as substitutes for results.
- Audit policy changes and retain the policy version used for each award.

## Example

A school program proposes an update that promises faster execution. The kernel sees the expected benefit, token cost, compatibility impact, and risk. It can accept, defer, or refuse. If it accepts, it records the prior benchmark, test environment, actual speed, resource use, and regressions. If the update disappoints, a school-disappointment wrapper may annotate the associated token event and trigger review. The original record remains intact; a correction is appended.

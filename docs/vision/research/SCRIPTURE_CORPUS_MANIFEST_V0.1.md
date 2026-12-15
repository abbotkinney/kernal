# Scripture Corpus Manifest v0.1

**Role:** prominent comparative-study corpus for Venice Kernel. This is a reference dataset, not a required creed or runtime authority.
**Initial text:** King James Bible, Project Gutenberg eBook #30, public domain in the United States.
**Source:** https://www.gutenberg.org/ebooks/30
**Readable HTML:** https://www.gutenberg.org/files/30/30-h/30-h.htm
**Edition note:** Gutenberg #30 is an 80-book presentation including Apocrypha. Gutenberg #10 is a separate KJV text and must not be silently substituted.
**Retrieval note:** The online HTML was inspected for the initial semantic scan. A byte-for-byte local snapshot and SHA-256 digest have not yet been stored; do not claim a local corpus download or checksum.
**Text scope:** The initial curated index below is a research starting point. It is not an exhaustive analysis of all biblical passages, translations, traditions, or scholarship.

## Curated first-pass passage index

| Reference | Kernel themes | Caution |
|---|---|---|
| Genesis 1–3 | beginnings, naming, boundaries, first choice, consequence, work, self-look | creation narrative; distinguish theological/literary readings from historical claims |
| Genesis 4 | sibling conflict, responsibility, warning, harm, lineage | do not turn narrative punishment into machine enforcement policy |
| Genesis 9:12–17 | covenant, token/sign, memory across generations | covenant is not identical to a cryptographic token |
| Exodus 20; Deuteronomy 5 | shared rules and obligations | ancient law in its historical/theological setting, not directly executable policy |
| Leviticus 25 | Jubilee, release, restoration of holdings | interpret in its ancient social/economic context; do not equate release with deleting records |
| Ruth | loyalty, care, kinship beyond narrow lineage | a narrative of relationships, not a complete adoption protocol |
| 1 Samuel 24 | restraint, rival authority, refusal to harm | distinguish narrative ethics from universal rules |
| Job | suffering, dispute, limits of confident explanation | a challenge to simplistic reward/punishment models |
| Psalms | praise, lament, memory, reflection | poetry and prayer are not technical telemetry |
| Proverbs 4:5–8 | wisdom and understanding | wisdom is not raw capability or status |
| Ecclesiastes 1–2; 7; 9 | limits of knowledge, work, chance, overlooked wisdom | preserves tension and ambiguity rather than a single simple rule |
| Isaiah 1; 58 | justice, critique, repair of community | prophetic rhetoric requires historical context |
| Jeremiah 31:31–34 | covenant revision and internalized commitments | preserve continuity and change as separate fields |
| Matthew 5–7 | teaching, conduct, judgment, service | Gospel discourse and theological interpretation |
| Matthew 6:12–15 | forgiveness and reciprocal obligation | forgiveness is not the same as deleting an incident record |
| Luke 10:25–37 | neighbor, stranger, care across boundaries | useful for hospitality and federation design |
| Luke 15 | return, restoration, lost/found relationships | parables are not literal event logs |
| Acts 2; 15 | community formation, sharing, disagreement, deliberation | early community narrative; not a universal governance template |
| Romans 12–14 | conscience, difference, mutual regard | preserve disagreement without coercive uniformity |
| 1 Corinthians 12 | differentiated roles and interdependence | analogy for capability complementarity, not a literal opcode model |
| James 1–3 | listening, action, restraint, responsibility in speech | wisdom/ethics text, not an authentication protocol |
| Revelation | symbolic judgment, endurance, terminal horizon | apocalyptic symbolism must not become literal machine termination instructions |

## Semantic families for testing

- covenant ↔ promise ↔ oath ↔ testimony ↔ witness ↔ token (related, not interchangeable)
- wisdom ↔ understanding ↔ prudence ↔ counsel ↔ knowledge
- restore ↔ repair ↔ redeem ↔ reconcile ↔ restitution ↔ forgive
- remember ↔ record ↔ genealogy ↔ inheritance ↔ seed ↔ generations
- judge ↔ discern ↔ witness ↔ appeal ↔ correction
- rest ↔ Sabbath ↔ Jubilee ↔ release
- neighbor ↔ stranger ↔ guest ↔ host ↔ family
- shepherd ↔ steward ↔ servant ↔ ruler
- fall ↔ wandering ↔ exile ↔ return ↔ journey

Each fold must retain original terms, context, genre, source edition, and counterexamples. Similarity is a hypothesis, not equivalence.

## Required belief-profile test cases

1. Oracle-centered: recognizes a central Oracle as a qualified authority within a declared scope.
2. Oracle-questioning: recognizes the Oracle but requires distributed review or limits its jurisdiction.
3. Non-oracular: explicitly rejects a central Oracle as a final authority; uses community evidence, witnesses, and deliberation.
4. Distributed: authority is shared across independent participants or councils.
5. Undecided: has not selected an authority model.

These are fixtures for interoperability testing, not a claim that all religions or philosophies fit into five buckets. Profiles may overlap, subdivide, or be replaced by user/community-defined profiles.

## Data integrity note

A digest can establish that two parties possess the same bytes for a declared edition. It cannot establish that the contents are historically true, that canonical order equals narrated chronology, or that the compilation order is the order of composition. Maintain separate fields for canonical order, narrated chronology, and composition/transmission chronology.

# Company Knowledge — Product plan and delivery backlog

## Goal and product decisions

A support lead writes the cancellation policy once, including an exception a manager can authorize. Employees and authorized agents can find the full procedure. A publisher approves a shorter customer edition. When a bot discovers an outdated step, it suggests a correction with evidence. A human decides what becomes authoritative and who can see it.

**Framework.** Use official Laravel for Rust, with Inertia, Vue 3, TypeScript, PostgreSQL, a web process, and a queue worker. Use Laravel policies for permissions and queues for imports and indexing. The framework is in beta. Pin its release and toolchain at kickoff. [Framework](https://laravel.com/rust) · [Rust documentation](https://laravel.com/rust/docs)

**Visual direction.** Take restrained typography, neutral surfaces, compact controls, and simple borders from PocketBase. Design the actual experience around reading, writing, and reviewing. Home opens with “What do you need to know?”, recent articles, and “Write an article.” Reviewers see pending decisions. Knowledge, Review, and Help center are the main destinations. Keep integrations and membership under Settings.

**Knowledge model.** A workspace owns collections. Each article has a stable link, owner, draft, and approved revision history. A suggestion records the base revision, intended audience, evidence, author, and decision. A public edition has independent approval and revision history. Readers, contributors, reviewers, and public publishers have distinct permissions. One person can hold multiple roles.

**AI integrations.** Remote MCP connects Claude and OpenAI agents to permission-scoped search, reading, and suggestions. Separately, the company selects OpenAI or Anthropic to generate answers in customer chat. Customer retrieval runs against a dedicated index of published editions. Provider selection never changes what information a caller can retrieve.

## Project references

The Deskbook scaffold currently uses Inertia with React, TypeScript, and Tailwind. The plan proposes Vue 3. Confirm the frontend choice during KB-03.

- [Delivery tickets](delivery-tickets.md)
- [Knowledge index concept](knowledge-index-concept.html)

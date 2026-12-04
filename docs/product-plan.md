# Company Knowledge — Product plan and delivery backlog

## Goal and product decisions

A support lead writes the cancellation policy once, including an exception a manager can authorize. Employees and authorized agents can find the full procedure. A publisher approves a shorter customer edition. When a bot discovers an outdated step, it suggests a correction with evidence. A human decides what becomes authoritative and who can see it.

**Framework.** Use official Laravel for Rust, with Inertia, React, TypeScript, PostgreSQL, a web process, and a queue worker. Use Laravel policies for permissions and queues for imports and indexing. The framework is in beta. Pin its release and toolchain at kickoff. [Framework](https://laravel.com/rust) · [Rust documentation](https://laravel.com/rust/docs)

**UI design.** The [Deskbook visual style guide](deskbook-styleguide.html) governs every Deskbook UI, including account, workspace, public, and embedded experiences. Add missing patterns and examples to the guide as proposals. Show Ryan every proposed UI change, along with any additions to the guide, for explicit approval before implementation.

**Product navigation.** Home opens with “What do you need to know?”, recent articles, and “Write an article.” Reviewers see pending decisions. Knowledge, Review, and Help center are the main destinations. Keep integrations and membership under Settings.

**Knowledge model.** A workspace owns collections. Each article has a stable link, owner, draft, and approved revision history. A suggestion records the base revision, intended audience, evidence, author, and decision. A public edition has independent approval and revision history. Readers, contributors, reviewers, and public publishers have distinct permissions. One person can hold multiple roles.

**AI integrations.** Remote MCP connects Claude, ChatGPT, Grok, and compatible API agents to permission-scoped search, reading, and suggestions. Separately, the company selects OpenAI or Anthropic to generate answers in customer chat. Customer retrieval runs against a dedicated index of published editions. Provider selection never changes what information a caller can retrieve.

## Save an answer from a conversation

With the Deskbook connector enabled, an employee can say “add this to our KB” or “add to Deskbook” after explaining a company process. Deskbook suggests a title and collection, captures the question and reusable answer, and preserves any conditions or exceptions. The employee can finish in chat without opening an editor or choosing tags.

If an approved article already answers the question, the bot replies with its link. If the conversation changes the answer, it proposes an edit to that article. A new topic becomes an internal draft. The bot returns a review link and identifies what is pending. A human reviewer decides when the answer becomes available to teammates.

For example, someone explains account recovery in Claude and asks to save it. After approval, a teammate in a fresh Grok or ChatGPT conversation asks “How does a customer get back in if they lost access to their old inbox?” The connected bot searches Deskbook and cites the approved procedure, even though the teammate never mentions Deskbook or uses the article title.

## Project references

Deskbook uses the scaffold’s Inertia, React, TypeScript, and Tailwind frontend.

- [Delivery tickets](delivery-tickets.md)
- [Deskbook visual style guide](deskbook-styleguide.html)

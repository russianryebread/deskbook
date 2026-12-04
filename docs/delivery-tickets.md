# Deskbook delivery tickets

[Product plan](product-plan.md)


IDs are stable. Dependencies are immediate prerequisites. Each row describes one deliverable and its acceptance test.

### 1. Internal knowledge base

| ID | Deliverable | Depends on | Acceptance criteria |
|---|---|---|---|
| KB-01 | Define the pilot question set | — | A support lead supplies 20 real questions with expected answers, sources or handoff, and audience. Include exact terms, paraphrases, a private exception, and a future policy change. |
| KB-02 | Prototype authoring, reading, and review | — | Three non-technical users try finding a policy, writing an answer, and reviewing a suggestion. Revise confusing labels or layouts before freezing shared controls. |
| KB-03 | Establish Laravel Rust foundation | — | A pinned build serves a Vue page through Inertia, runs a PostgreSQL migration, checks an authorization policy, and completes a queued job in staging. |
| KB-04 | Add login, invitations, and collection roles | 03 | An owner invites a teammate and assigns scoped access. Direct links and navigation enforce the same permissions. Removing membership revokes access. |
| KB-05 | Ship article editor and reader | 02, 04 | A contributor can start from a FAQ, procedure, policy, or blank page, save and resume a draft, assign an owner, and attach evidence. Readers get a legible article with headings and a stable link. |
| KB-06 | Approve and version internal articles | 05 | A reviewer approves a revision. Readers get the currently effective version. Future-dated changes take effect on schedule. History records who approved each change. Restoring a revision records a new decision. |
| KB-07 | Deliver human search and browse | 06 | With AI disabled, employees can browse topics and search titles, aliases, and body text. Results show matching excerpts and links. Unauthorized titles, snippets, and drafts never appear. |

### 2. Useful on first login

| ID | Deliverable | Depends on | Acceptance criteria |
|---|---|---|---|
| KB-08 | Guide the first-run interview | 02, 04 | Collect company context and three recurring questions. Users can type answers, paste an FAQ, or upload text or Markdown. Progress survives leaving and returning. |
| KB-09 | Prepare starter articles | 05, 08 | Each answer becomes an editable draft with its source. Unknown facts prompt follow-up. Retrying an import preserves edits and avoids duplicates. Direct entry works without an AI key. |
| KB-10 | Verify the first answers | 07, 09 | An owner reviews drafts, approves selected answers, retries the original questions, opens the cited articles, and invites a colleague. Measure time to first verified answer. |

### 3. Governed agent access

| ID | Deliverable | Depends on | Acceptance criteria |
|---|---|---|---|
| KB-11 | Connect remote MCP identities | 04 | Employee connections inherit employee permissions. Admins create named, revocable bot identities scoped by collection and by action. |
| KB-12 | Expose search and read tools | 07, 11 | Claude and an OpenAI Responses API agent can find and read approved articles. Results include section, link, and revision. Direct and historical reads enforce current permissions. |
| KB-13 | Accept and track agent suggestions | 06, 11 | Agents propose additions, edits, or retirement with evidence and base revision where applicable. Retries return the same proposal. Agents can check status and feedback. Pending proposals stay out of retrieval. |
| KB-14 | Deliver the human review inbox | 02, 13 | Reviewers see changed wording, evidence, author, and audience. They can edit and approve, decline, or request changes. Overlapping edits require resolution. Concurrent approvals create one recorded decision. |
| KB-15 | Validate the correction loop | 12, 14 | In both clients, read a policy, suggest a correction, verify the old answer while pending, approve as a human, and retrieve the new revision. Repeat with rejection and revoked access. |

### 4. Public help center and customer chat

| ID | Deliverable | Depends on | Acceptance criteria |
|---|---|---|---|
| KB-16 | Draft and approve public editions | 06 | A publisher drafts a standalone customer article or derives one from internal guidance, previews the exact customer content, and explicitly approves it. Later internal edits flag the edition for review. |
| KB-17 | Publish and withdraw public articles | 16 | Visitors browse, search, and share permanent links. Private evidence and attachments stay out of publication. Withdrawal immediately blocks new reads and retrieval through caches. Delayed jobs cannot restore withdrawn material. |
| KB-18 | Configure providers and public retrieval | 01, 17 | Admins can select and test OpenAI or Anthropic. The chat identity can read only its workspace’s published corpus. Compare keyword and vector retrieval on pilot questions. Record provider usage and handle limits. |
| KB-19 | Ship cited customer chat | 18 | Hosted and embedded chat cite public sources, ask clarifying questions, and offer a configured support handoff for missing answers. Both providers pass the scenarios. Article search works during a provider outage. |
| KB-20 | Preview both audiences and run pilot | 10, 15, 19 | Owners can test original onboarding questions as employee and visitor. Test two companies with overlapping titles across chat, search, links, caches, and attachments. Verify private material never enters public model requests. |

**Later tickets.** KB-21 groups unanswered questions into assignable drafts. KB-22 saves pilot questions as regression checks. KB-23 adds owner review reminders. KB-24 proposes updates when a connected source changes. KB-25 exports Markdown, revisions, and audience metadata.

**Start with KB-01 through KB-03 in parallel.** Release to the pilot when a new owner can teach an answer unaided, both agent clients complete the correction loop, and the private-exception scenario passes for employees and customers.

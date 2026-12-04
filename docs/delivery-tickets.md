# Deskbook delivery tickets

[Product plan](product-plan.md)


IDs are stable. Dependencies are immediate prerequisites. Each row describes one deliverable and its acceptance test.

### Implementation progress

| Work | Status | Verified or remaining |
|---|---|---|
| KB-03 Foundation | In progress | React pages, session authentication, authorization, and migrations passed the local PostgreSQL suite. The staging queue job still needs verification. |
| KB-04 Workspace access | In progress | Owners can grant or revoke contributor access and issue or cancel collection invitations through authenticated endpoints. HTTP tests cover invitation acceptance, expiry, revocation, and draft access across collections. Invitation delivery, reader and reviewer roles, and member management screens remain open. |
| KB-05 Drafts | In progress | Owners can save, reopen, edit, and search drafts. Stable article links and stale-edit protection are covered by HTTP tests. Templates, ownership assignment, and evidence attachments remain open. |
| Form layout | Implemented | Inline inputs and buttons share a height. Submit actions align right, with Cancel and Delete on the left. The [Forms page](deskbook-styleguide.html#forms) documents the approved pairings. |

### 1. Internal knowledge base

| ID | Deliverable | Depends on | Acceptance criteria |
|---|---|---|---|
| KB-01 | Define the pilot question set | — | A support lead supplies 20 real questions with expected answers, sources or handoff, and audience. Include exact terms, paraphrases, a private exception, and a future policy change. |
| KB-02 | Prototype authoring, reading, and review | — | Three non-technical users try finding a policy, writing an answer, and reviewing a suggestion. Revise confusing labels or layouts before freezing shared controls. |
| KB-03 | Establish Laravel Rust foundation | — | A pinned build serves a React page through Inertia, runs a PostgreSQL migration, checks an authorization policy, and completes a queued job in staging. |
| KB-04 | Add login, invitations, and collection roles | 03 | An owner invites a teammate and assigns scoped access. Direct links and navigation enforce the same permissions. Removing membership revokes access. |
| KB-05 | Ship article editor and reader | 02, 04 | A contributor can start from a FAQ, procedure, policy, or blank page, save and resume a draft, assign an owner, and attach evidence. Readers get a legible article with headings and a stable link. |
| KB-06 | Approve and version internal articles | 05 | A reviewer approves a revision. Readers get the currently effective version. Future-dated changes take effect on schedule. History records who approved each change. Restoring a revision records a new decision. |
| KB-07 | Deliver human search and browse | 06 | With AI disabled, employees can browse topics and search titles, aliases, and body text. Results show matching excerpts and links. Unauthorized titles, snippets, and drafts never appear. |

KB-04 first moved existing drafts into each workspace’s General collection. The SQLite upgrade test verified that article IDs, content, and edit versions survived the migration.

Contributor access uses the owner-only `PUT` and `DELETE /collections/{collection}/contributors/{user}` endpoints. Accounts with a grant can list or create drafts at `/collections/{collection}/articles` and use the existing article reader and editor links. The workspace home and its search still show the owner’s workspace.

Owners can issue or replace an invitation with `POST /collections/{collection}/invitations` and cancel it with `DELETE` on the same path. Both take an `email` body field. Issuing an invitation returns its one-time token and expiration in seven days. The owner shares the token privately. The recipient signs in with the invited email address and submits the `token` body field to `POST /collections/{collection}/invitation-acceptance`. Acceptance grants contributor access to that collection. Removing a contributor also cancels any pending invitation for their address in that collection.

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
| KB-12 | Expose search and read tools | 07, 11 | In a connected chat, an ordinary company question triggers a Deskbook lookup without an explicit search command. Index approved question wording, aliases, and topic terms so paraphrases find the relevant passage. Verify search and read through the OpenAI Responses API as well. Results include section, link, and revision. Direct and historical reads enforce current permissions. |
| KB-13 | Capture conversations and track agent suggestions | 06, 12 | Agents propose additions, edits, or retirement with evidence and base revision where applicable. Retries return the same proposal. Agents can check status and feedback. Pending proposals stay out of retrieval. On “add this to our KB” or “add to Deskbook,” capture the reusable question, answer, and exceptions while omitting unrelated conversation. Suggest a title and permitted collection. Link an existing answer, propose an edit when facts differ, or create an internal draft for a new topic. Reply with the article or review link and its status. |
| KB-14 | Deliver the human review inbox | 02, 13 | Reviewers see changed wording, evidence, author, and audience. They can edit and approve, decline, or request changes. Overlapping edits require resolution. Concurrent approvals create one recorded decision. |
| KB-15 | Validate capture and retrieval across chat apps | 12, 14 | Run the capture flow in the Claude, ChatGPT, and Grok chat apps in turn. After approval, have another employee ask a paraphrase in a fresh conversation in a different app. Verify it cites the approved revision without naming Deskbook. Repeat with an existing answer, a correction, rejection, and revoked access. While a correction is pending, verify readers still get the effective revision. |

### 4. Public help center and customer chat

| ID | Deliverable | Depends on | Acceptance criteria |
|---|---|---|---|
| KB-16 | Draft and approve public editions | 06 | A publisher drafts a standalone customer article or derives one from internal guidance, previews the exact customer content, and explicitly approves it. Later internal edits flag the edition for review. |
| KB-17 | Publish and withdraw public articles | 16 | Visitors browse, search, and share permanent links. Private evidence and attachments stay out of publication. Withdrawal immediately blocks new reads and retrieval through caches. Delayed jobs cannot restore withdrawn material. |
| KB-18 | Configure providers and public retrieval | 01, 17 | Admins can select and test OpenAI or Anthropic. The chat identity can read only its workspace’s published corpus. Compare keyword and vector retrieval on pilot questions. Record provider usage and handle limits. |
| KB-19 | Ship cited customer chat | 18 | Hosted and embedded chat cite public sources, ask clarifying questions, and offer a configured support handoff for missing answers. Both providers pass the scenarios. Article search works during a provider outage. |
| KB-20 | Preview both audiences and run pilot | 10, 15, 19 | Owners can test original onboarding questions as employee and visitor. Test two companies with overlapping titles across chat, search, links, caches, and attachments. Verify private material never enters public model requests. |

### 5. Slack integration

| ID | Deliverable | Depends on | Acceptance criteria |
|---|---|---|---|
| KB-26 | [Install Deskbook in Slack and ask with @deskbook](#kb-26-install-deskbook-in-slack-and-ask-with-deskbook) | 07 | A Deskbook admin connects a Slack workspace from Settings. A linked employee mentions `@deskbook` in a channel the app has joined and receives a private Slack answer with links to approved sources they can access. |

#### KB-26 Install Deskbook in Slack and ask with @deskbook

An employee can ask `@deskbook What's our expense reimbursement policy?` from a Slack channel and get a short, sourced answer in their private conversation with Deskbook. This lets employees ask from a shared channel even when the answer contains restricted knowledge.

- **Install and disconnect.** Add an **Add to Slack** button and connection status under Settings → Integrations. A Deskbook admin completes Slack OAuth with workspace approval where required. Bind each Slack installation to one Deskbook workspace. Request only the bot scopes needed for mentions and replies, protect stored tokens, and stop queued and new answers after disconnect, uninstall, or token revocation.
- **Link accounts.** When an employee first mentions the app, send a private link to connect their verified Slack identity to their signed-in Deskbook account. Scope the mapping to the installation and check current workspace membership and collection permissions on every answer. Unlinked users, removed members, and users from another Slack organization receive no company content.
- **Answer from approved knowledge.** Reuse Deskbook's permission-scoped retrieval. Answer from approved, currently effective revisions and cite stable Deskbook article links. If there is no supported answer, say so. If generation is unavailable, return authorized matching article links when available. Keep answers, source titles, excerpts, and link previews out of the originating channel.
- **Handle retries and outages.** Verify Slack signatures, durably queue accepted mentions, and acknowledge Slack within three seconds. Deduplicate by Slack event ID, ignore bot events, and honor Slack rate limits. Handle temporary failures with bounded retries. Record delivery status and failures without logging questions, answer text, or tokens.
- **Verify with two workspaces.** Install the app, link an employee, and ask the same question in two workspaces with different answers. Test restricted sources, an unlinked requester, revoked collection access, duplicate deliveries, provider failure, and uninstall with a queued answer. Confirm that citations open only for authorized readers and that each retried mention yields at most one reply.

[Slack OAuth](https://docs.slack.dev/authentication/installing-with-oauth/) · [Mention events](https://docs.slack.dev/reference/events/app_mention/) · [Events API](https://docs.slack.dev/apis/events-api/) · [Request verification](https://docs.slack.dev/authentication/verifying-requests-from-slack/) · [Posting replies](https://docs.slack.dev/reference/methods/chat.postMessage/)

**Later tickets.** KB-21 groups unanswered questions into assignable drafts. KB-22 saves pilot questions as regression checks. KB-23 adds owner review reminders. KB-24 proposes updates when a connected source changes. KB-25 exports Markdown, revisions, and audience metadata.

**Start with KB-01 through KB-03 in parallel.** Release to the pilot when a new owner can teach an answer unaided, Claude, ChatGPT, and Grok pass the cross-app capture and retrieval tests, and the private-exception scenario passes for employees and customers.

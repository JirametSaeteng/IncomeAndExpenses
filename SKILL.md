---
name: income-and-expenses-dioxus
description: Guardrails and domain knowledge for AI agents working in this pure-Rust Dioxus WASM expense tracker backed by Supabase (GoTrue auth + PostgREST data). Read before writing or modifying any code in this workspace.
---

# Agent Operating Manual — IncomeAndExpenses

A **100% Rust** web application. UI, styling, routing, auth, data fetching, and
aggregation are all Rust compiled to WebAssembly. Read this file before proposing
or making changes.

## 1. Hard guardrails — non-negotiable

Project invariants. If a task appears to require breaking one, **stop and raise it
with the user** rather than working around it.

| # | Rule |
|---|------|
| G1 | **Never create a standalone `.html`, `.css`, or `.js` file.** Not in `assets/`, not at the repo root, not "just for testing". `dx` generates the host document in memory. |
| G2 | **No JS interop as a shortcut.** No `inline_js`, no `js_sys::eval`, no `<script>` injection. Typed `web-sys` bindings are allowed (see `state/storage.rs`); hand-written JS is not. |
| G3 | **All markup is `rsx!`.** No `dangerous_inner_html` for layout, ever. |
| G4 | **All styling is Rust.** Reusable rules, pseudo-classes, media queries, and keyframes go in `theme::GLOBAL_CSS`; values computed from data go in inline `style:` attributes. |
| G5 | **All I/O goes through `src/api/`.** Nothing outside that module constructs a URL or a header. Responses deserialize into `src/models/` types — never hand a `serde_json::Value` to the UI. |
| G6 | **Never commit a `service_role` key or any secret.** Only the `anon` key ships, and only because RLS is enabled. See §7. |
| G7 | **`src/logic/` stays pure.** No I/O, no signals, no `web_sys`, no ambient clock or timezone. That purity is what makes it testable with plain `cargo test`. |
| G8 | **Never mutate state during render.** Signal writes belong in event handlers, `spawn`, or inside a `use_resource` future. A write in the render body causes an infinite re-render loop. |

## 2. Layout and responsibilities

```
src/
├── main.rs        Entry point. Starts the app; nothing else.
├── app.rs         Root: injects GLOBAL_CSS, provides session, gates auth.
├── route.rs       Typed Route enum (router feature).
├── theme.rs       Design tokens + GLOBAL_CSS.
│
├── models/        Data only. No I/O, no UI. Base of the dependency graph.
│   ├── transaction.rs   Transaction, TransactionKind, NewTransaction
│   ├── summary.rs       DailySummary, GrandTotals
│   └── session.rs       Session, User, Credentials
│
├── api/           The ONLY module that performs network I/O.
│   ├── client.rs        Config, header/auth handling, the single send path
│   ├── error.rs         ApiError
│   ├── auth.rs          sign_in, sign_up, sign_out, refresh
│   ├── transactions.rs  list, create, delete
│   └── settings.rs      has_pin, set_pin, verify_pin, clear_pin (RPC)
│
├── logic/         Pure transformations. Unit-tested.
│   ├── aggregate.rs     aggregate_by_date, grand_totals
│   ├── format.rs        format_amount, format_signed
│   └── username.rs      normalize, to_email, from_email
│
├── state/         Cross-cutting app state.
│   ├── session.rs       SessionState signal (context-provided)
│   ├── storage.rs       localStorage persistence via web-sys
│   └── timezone.rs      browser_offset() — the one ambient-TZ read
│
├── components/    Presentation. Render props, raise events.
└── views/         Screens. Own data flow, submission state, navigation.
```

### Dependency direction — strictly one-way

```
views ──> components ──> logic ──┐
   │           │                 ├──> models
   └───────────┴──> api ─────────┘
                     ▲
                   state ──> api   (one edge: SessionState::renew)
```

`models` depends on nothing internal. `api` never reads `state`. Do not introduce
a back-edge — no `DailySummary` method that fetches, no `api` function that reads
a signal.

### Where does new code go?

| Task | Location |
|---|---|
| New endpoint | `api/` — return a domain type or `ApiError` |
| New calculation | `logic/` — pure, plus a unit test |
| New screen | `views/` + a `Route` variant |
| Reusable widget | `components/` |
| New field on a row | `models/transaction.rs` **and** the `COLUMNS` const in `api/transactions.rs` |
| New style | `theme::GLOBAL_CSS` |

## 3. The core domain transformation

```rust
pub fn aggregate_by_date(transactions: Vec<Transaction>, tz: FixedOffset) -> Vec<DailySummary>
```

Preserve these properties:

* **Grouping key** is `Transaction::day_in(tz)`.
* **Ordering** is newest day first. A `BTreeMap<NaiveDate, _>` gives ascending
  order for free; a single `.rev()` produces descending. Do not replace it with a
  `HashMap` + `sort_by` — strictly more code and more work.
* **Within a day**, transactions are newest-first.
* **Invariant:** `net_balance == total_income - total_expense`, by construction.
  A test asserts this; keep it passing.
* **`amount` is always a non-negative magnitude.** Direction lives in
  `TransactionKind`, never in the sign. A negative `amount` is a data bug, not an
  expense — the DB `CHECK` enforces it and `parse_amount` rejects it.

### Timezone policy

The offset is an **explicit parameter**, never ambient `Local` inside `logic`.
Timezone decides which card a late-evening transaction lands on, so it stays
visible at the call site and pinnable in tests. `state::browser_offset()` is the
single place the platform value is read. If you need full DST-correct historical
bucketing, that is a product change (it needs a real tz database) — raise it.

## 4. Supabase conventions

**Data (PostgREST)** — `{url}/rest/v1/{table}`
* Both headers on every request: `apikey: <anon key>` and
  `Authorization: Bearer <access token>`. `client::request` applies them; do not
  hand-roll.
* **Always name columns explicitly in `select`.** Never `select=*` — the explicit
  list documents the contract with `models::Transaction`.
* Inserts use `Prefer: return=representation` so the UI shows the server's row.
* Filter syntax: `?occurred_at=gte.2026-07-01`, `?kind=eq.expense`, `?id=eq.<uuid>`.

**Auth (GoTrue)** — `{url}/auth/v1/…`
* `token?grant_type=password`, `signup`, `logout`, `token?grant_type=refresh_token`.
* The access token is what makes `auth.uid()` resolve inside RLS policies. Without
  it, queries return an empty list — not an error.

**Error handling** — read the body as **text before judging status**. PostgREST and
GoTrue both return structured JSON errors; `client::extract_message` surfaces their
`message`/`hint`. When adding a failure mode, add an `ApiError` variant and a
`Display` arm with an actionable hint — never a bare `String`.

## 5. Dioxus patterns used here (0.7)

* **Async data** → `use_resource`. `None` = in flight; `Some(Result)` = settled.
  Re-fetch with `.restart()`.
* Read a resource with `.cloned()` **before** the `rsx!` block. Holding a read
  guard across the render body and then writing the same signal from a handler is
  the classic borrow panic.
* **Never hold a signal borrow across an `.await`.** Clone what you need inside a
  scope first — see `SessionState::renew`.
* **Components take owned props** and derive `PartialEq`. That is why the model
  types derive `Clone + PartialEq`.
* **Keys on lists**: `key: "{summary.date}"` / `key: "{transaction.id}"`. Never the
  loop index.
* **`event.prevent_default()` on every form submit**, or the browser performs a
  native navigation and reloads the WASM bundle mid-submit.
* **No `alert` / `confirm` / `prompt`.** Browser modals block the event loop.
  Use inline UI.
* Every non-happy path gets a named component (`LoadingState`, `EmptyState`,
  `ErrorState`, `SetupState`). Do not collapse them into inline conditionals.

## 6. Auth model

`app::App` gates on the session **above** the router: routes only exist for a
signed-in user, which removes redirect-loop handling from every view. The URL is
untouched, so a deep link resolves after login.

### Usernames are synthetic emails

The UI collects a **username**; GoTrue only understands emails. `logic/username.rs`
bridges the two (`alice` → `alice@expense.invalid`). Rules:

* **Normalize before sending.** `logic::normalize` lowercases and validates;
  without it `Alice` and `alice` become two accounts.
* **Never build the address by hand.** `Credentials::for_username` is the only
  constructor, and its fields are private, so an unnormalized username cannot
  reach the wire.
* **`EMAIL_DOMAIN` is load-bearing.** Changing it orphans every existing account.
* GoTrue **rejects `.local` and `example.com`** as invalid domains. `.invalid`
  (RFC 2606) is accepted and undeliverable — both properties are required.
* Because the addresses are undeliverable, **email confirmation must be off** in
  the project's Auth settings, or signup can never complete.

### The optional PIN

A second step after the password, when the account has one. Two rules:

* **Do not commit the session until the PIN verifies.** `views/login.rs` parks it
  in a local signal; `session.set` writes to `localStorage` and flips the gate, so
  calling it early would let an unverified user reach a route.
* **Verification happens in Postgres**, never the client. `pin_hash` has no column
  grant for `authenticated`; only the four `SECURITY DEFINER` functions touch it.

A PIN is a **convenience lock, not a security boundary** — a valid JWT already
exists when it is asked for. Do not describe it as a second password, in code
comments or UI copy.

Session lifecycle:
1. `SessionState::restore()` seeds from `localStorage` on boot.
2. A rejected access token (`401`) triggers **one** `renew()` via the refresh
   token, then one retry — a returning user is not bounced to login for a merely
   stale token.
3. A failed renewal clears the session; the gate returns them to login.
4. Sign-out clears locally **first**, then calls the server best-effort. A failed
   logout must never strand the user in a signed-in UI.

## 7. Security model

The `anon` key is **public** — it is compiled into the WASM bundle and visible to
anyone who opens the page. **Row Level Security is the only thing protecting the
data.** Every table needs owner-scoped policies before it ships:

```sql
alter table public.transactions enable row level security;

create policy "owners read own rows" on public.transactions
  for select to authenticated using (auth.uid() = user_id);

create policy "owners insert own rows" on public.transactions
  for insert to authenticated with check (auth.uid() = user_id);

-- Grants are checked BEFORE RLS. Policies alone are not enough.
grant select, insert, delete on public.transactions to authenticated;
```

**RLS without grants fails closed, loudly.** Postgres consults table grants first,
so a table with perfect policies and no grant rejects every query with
`42501 permission denied` — the user logs in fine, then nothing works. This has
bitten this project once already. When adding a table, write the `grant` in the
same migration as the policies.

Distinguish the two failure signatures:

| Symptom | Cause |
|---|---|
| `42501 permission denied for table …` | Missing **grant** |
| Empty list, no error | Missing or non-matching **policy** |

That second row is why `EmptyState` exists, and why a "no data" report should
always prompt an RLS check.

`user_id` is filled by the column default `auth.uid()`, and `NewTransaction`
deliberately has **no `user_id` field** — a client-spoofed owner is
unrepresentable, not merely discouraged. Keep it that way.

**Secrets never reach the client.** `user_settings.pin_hash` is the model: no
column grant, reachable only through `SECURITY DEFINER` functions. Since `DEFINER`
bypasses RLS, every such function must filter on `auth.uid()` itself and pin its
`search_path` — that filter is the only thing scoping it to the caller.

Schema lives in `supabase/migrations/`. Apply changes as a new migration and keep
the file in the repo; the database is not the source of truth.

## 8. Configuration

WASM has no process environment. `SUPABASE_URL`, `SUPABASE_ANON_KEY`, and the
optional `SUPABASE_TABLE` are read with `option_env!` at **compile time**;
`build.rs` emits `rerun-if-env-changed` so a credential change forces a rebuild.
`std::env::var` returns nothing in the browser — do not reach for it.

## 9. Before reporting a task complete

```bash
cargo fmt
cargo check --target wasm32-unknown-unknown   # must be warning-free
cargo test                                    # logic, parsing, deserialization
```

Then confirm, honestly:

- [ ] No `.html` / `.css` / `.js` file was added anywhere (`git status` — check).
- [ ] New I/O lives in `api/` and returns a typed `ApiError`.
- [ ] New transformation lives in `logic/`, is pure, and has a unit test.
- [ ] No signal is written during render, and none is held across an `await`.
- [ ] New tables have RLS policies **and** a matching `grant` (§7).
- [ ] Schema changes are committed as a file in `supabase/migrations/`.
- [ ] Every CSS class used in `rsx!` actually exists in `theme::GLOBAL_CSS` — a
      typo compiles and passes tests, then renders unstyled.
- [ ] No secret in the diff.

If a check fails, say so and include the output. Do not report a partially-working
change as done.

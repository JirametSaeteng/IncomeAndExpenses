# Expense Tracker — Pure Rust / Dioxus / Supabase

A personal income & expense tracker. Sign in, record transactions, and see them
aggregated into per-day summaries. Data lives in Supabase PostgreSQL, scoped to
each user by Row Level Security.

The entire frontend — layout, styling, routing, auth, state, HTTP — is Rust
compiled to WebAssembly. **There is no `.html`, `.css`, or `.js` file in this
repository**, and that constraint is enforced for contributors (human and AI) in
[`SKILL.md`](./SKILL.md).

---

## Tech stack

| Layer | Choice | Notes |
|---|---|---|
| UI | [Dioxus](https://dioxuslabs.com) 0.7 (`web`, `router`) | Components in `rsx!`, typed routes, WASM target |
| HTTP | `reqwest` 0.12 | Compiles to the browser `fetch` API on `wasm32`; `default-features = false` keeps native TLS out |
| Serialization | `serde`, `serde_json` | Typed decoding into `models/` |
| Dates | `chrono` (`wasmbind`) | `DateTime<Utc>` on the wire, `NaiveDate` as the grouping key |
| Auth | Supabase GoTrue | Username + password, optional PIN, refresh-token renewal, session in `localStorage` |
| Data | Supabase PostgREST | Per-user RLS; the JWT is what makes `auth.uid()` resolve |
| Styling | `theme::GLOBAL_CSS` (a Rust `&'static str`) | Injected via `document::Style`; light/dark aware |

## Architecture

```
                     ┌─────────────── app.rs ───────────────┐
                     │  GLOBAL_CSS · session · auth gate    │
                     └───────┬──────────────────┬───────────┘
                    no session│                 │session
                             ▼                  ▼
                       views::Login      Router<Route>
                                                │
                                    ┌───────────┴───────────┐
                                    ▼                       ▼
                              Dashboard               AddTransaction
                                    │                       │
        api::transactions::list ◄───┤                       ├──► api::transactions::create
                                    ▼                       ▼
                        logic::aggregate_by_date      components::TransactionForm
                                    │
                                    ▼
                      TotalsStrip + DailySummaryCard × N
```

Layering is strictly one-way — `views → components → {logic, api, state} → models`.
`models` depends on nothing internal; `api` never reads state. Full module map and
the rules for where new code goes are in [`SKILL.md`](./SKILL.md) §2.

```
src/
├── main.rs      Entry point
├── app.rs       Root: styles, session provider, auth gate
├── route.rs     Typed Route enum
├── theme.rs     Design tokens + GLOBAL_CSS
├── models/      transaction · summary · session
├── api/         client · error · auth · transactions · settings   ← the only I/O
├── logic/       aggregate · format · username             ← pure, unit-tested
├── state/       session · storage · timezone
├── components/  header · cards · rows · form · states
└── views/       login · dashboard · add · settings · layout · not_found
```

---

## Database setup

Run once in the Supabase SQL editor. **The RLS policies are not optional** — see
[Security model](#security-model).

```sql
create table if not exists public.transactions (
  id          uuid primary key default gen_random_uuid(),
  user_id     uuid          not null default auth.uid()
                            references auth.users (id) on delete cascade,
  occurred_at timestamptz   not null default now(),
  kind        text          not null check (kind in ('income', 'expense')),
  amount      numeric(14,2) not null check (amount >= 0),
  category    text,
  note        text
);

create index if not exists transactions_user_occurred_idx
  on public.transactions (user_id, occurred_at desc);

alter table public.transactions enable row level security;

create policy "owners read own rows" on public.transactions
  for select to authenticated using (auth.uid() = user_id);

create policy "owners insert own rows" on public.transactions
  for insert to authenticated with check (auth.uid() = user_id);

create policy "owners delete own rows" on public.transactions
  for delete to authenticated using (auth.uid() = user_id);

-- Not optional, and easy to miss. Postgres checks table grants *before* RLS,
-- so without this every query fails with 42501 `permission denied` even though
-- the policies above are correct — you log in fine, then see nothing work.
grant select, insert, delete on public.transactions to authenticated;
```

Two design points worth keeping:

- `amount` is a **non-negative magnitude**; direction lives in `kind`. A row can
  never contradict itself (no negative "income").
- `user_id` defaults to `auth.uid()`, and the client's `NewTransaction` type has
  **no `user_id` field** — spoofing an owner is unrepresentable, not merely
  discouraged.

### Settings and the optional PIN

```sql
create extension if not exists pgcrypto with schema extensions;

create table if not exists public.user_settings (
  user_id    uuid primary key references auth.users (id) on delete cascade,
  pin_hash   text,
  updated_at timestamptz not null default now()
);

alter table public.user_settings enable row level security;

create policy "owners read own settings"   on public.user_settings
  for select to authenticated using (auth.uid() = user_id);
create policy "owners insert own settings" on public.user_settings
  for insert to authenticated with check (auth.uid() = user_id);
create policy "owners update own settings" on public.user_settings
  for update to authenticated using (auth.uid() = user_id)
                                with check (auth.uid() = user_id);

-- `pin_hash` is deliberately absent from the SELECT grant: the digest must
-- never reach the browser, where it could be brute-forced offline.
grant select (user_id, updated_at) on public.user_settings to authenticated;
grant insert, update on public.user_settings to authenticated;
```

Four `SECURITY DEFINER` functions — `has_pin`, `set_pin`, `verify_pin`,
`clear_pin` — are the only things that can read or write `pin_hash`. Because
`DEFINER` bypasses RLS, each one filters on `auth.uid()` itself; that check is
the only thing scoping them to the caller.

The SQL above is reproduced for reading; the **authoritative** schema is the set
of migrations in [`supabase/migrations/`](./supabase/migrations), which includes
the full function definitions. Apply them to a fresh project with
`supabase db push`, or paste them into the SQL editor in filename order.

The PIN is a **convenience lock, not a security boundary**. It is asked for
after the password, when a valid JWT already exists, so anyone with devtools can
skip it. It guards an unlocked device; the password and RLS guard the data.

---

## Environment variables

WebAssembly has no process environment, so credentials are baked in at **compile
time** via `option_env!`. `build.rs` registers `rerun-if-env-changed`, so changing
a value forces a rebuild rather than silently reusing a stale bundle.

| Variable | Required | Description |
|---|---|---|
| `SUPABASE_URL` | yes | `https://<project-ref>.supabase.co` |
| `SUPABASE_ANON_KEY` | yes | The **anon / public** key. Never the `service_role` key. |
| `SUPABASE_TABLE` | no | Defaults to `transactions` |

Copy `.env.example` to `.env` for reference, then export the values:

```powershell
# PowerShell
$env:SUPABASE_URL      = "https://your-project-ref.supabase.co"
$env:SUPABASE_ANON_KEY = "eyJhbGciOi..."
```

```bash
# Bash
export SUPABASE_URL="https://your-project-ref.supabase.co"
export SUPABASE_ANON_KEY="eyJhbGciOi..."
```

If they are missing, the app still builds and runs — it renders a setup checklist
instead of an unexplained login failure.

---

## Local setup

```bash
# 1. Toolchain
rustup target add wasm32-unknown-unknown
cargo install dioxus-cli --version "^0.7"     # provides `dx`

# 2. Credentials (above), then:
dx serve                                       # http://localhost:8080, hot reload
```

### Turn off email confirmation first — required

Login is by **username**, not email. GoTrue has no username mode, so a username
is mapped onto a synthetic address (`alice` → `alice@expense.invalid`); see
`src/logic/username.rs`.

Those addresses are undeliverable by design — `.invalid` is reserved by RFC 2606
and can never resolve. So if the project requires email confirmation, **signup
cannot complete**: GoTrue tries to send mail that will never arrive, and returns
a rate-limit error instead of a session.

Disable it once, in Dashboard → **Authentication → Sign In / Providers → Email →
Confirm email**.

(Two domains that seem obvious do not work: GoTrue rejects both `.local` and
`example.com` as invalid. `.invalid` is accepted *and* undeliverable, which is
why it was chosen.)

On first run, use **Create an account** on the login screen and pick a username
(3–30 characters, starting with a letter). A PIN is optional and can be added
later under **Settings**.

Other commands:

```bash
cargo check --target wasm32-unknown-unknown    # fast type-check (warning-free)
cargo test                                     # 28 tests: aggregation, parsing, usernames, PINs
cargo fmt
dx build --release                             # optimized bundle → ./dist
```

`cargo run` will **not** work — this is a WASM binary; use `dx serve`.

---

## Deployment

`dx build --release` emits a fully static bundle in `dist/`, deployable to any
static host.

### Vercel

```bash
dx build --release
npx vercel deploy --prebuilt dist
```

For a CI build, set `SUPABASE_URL` and `SUPABASE_ANON_KEY` as build-time
environment variables in the project settings — they are consumed during
`cargo build`, not at runtime.

The app uses client-side routing, so unknown paths must fall through to the
bundle (`vercel.json`):

```json
{ "rewrites": [{ "source": "/(.*)", "destination": "/index.html" }] }
```

### PWA

Adding a manifest and service worker is the one place the no-`.js` rule bends: a
service worker **must** be a `.js` file served from the origin root — a browser
platform requirement, not a UI file. Treat it as a deployment artifact, keep all
application logic in Rust, and note the exception in `SKILL.md` before adding it.

### Security model

The `anon` key ships inside the WASM bundle and is visible to anyone who opens the
page. That is by design — Supabase's `anon` key is public. **Row Level Security is
the only thing protecting your data.**

- Verify every policy above is active before deploying.
- A missing policy looks like an *empty list*, not an error — if data "disappears",
  check RLS first.
- Never put the `service_role` key in this project. It bypasses RLS entirely.

---

## Working in this repo (AI agents included)

Read [`SKILL.md`](./SKILL.md) first. The short version:

* No standalone `.html`, `.css`, or `.js` files — styling belongs in `theme.rs`.
* No JS interop shortcuts; typed `web-sys` only. No `dangerous_inner_html`.
* All I/O in `api/`, returning a typed `ApiError`.
* Transformations in `logic/`: pure, with a unit test.
* Never write a signal during render, or hold one across an `await`.
* Never commit a `service_role` key.

---

## Roadmap

Deliberately not built yet, in rough priority order:

1. **Edit an existing transaction** — the form component already takes a validated
   payload, so it mostly needs an `update` in `api/transactions.rs`.
2. **Month / date-range filtering** — PostgREST supports it (`occurred_at=gte.…`);
   pair it with pagination and raise `FETCH_LIMIT`.
3. **Category breakdown** — a second pure function in `logic/`.
4. **Server-side aggregation** — move the daily rollup into a Postgres view once
   row counts make client-side folding noticeable (thousands, not hundreds).

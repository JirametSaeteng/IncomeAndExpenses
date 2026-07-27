-- The pre-existing tables came from a different project design (integer ids,
-- a homegrown users/password_hash auth) and were all empty. Replace them with
-- the schema this app expects: uuid ids scoped to Supabase Auth via auth.uid().

drop table if exists public.transactions cascade;
drop table if exists public.categories   cascade;
drop table if exists public.users        cascade;

drop type if exists public.transaction_type cascade;
drop type if exists public.category_type    cascade;

create table public.transactions (
  id          uuid primary key default gen_random_uuid(),
  user_id     uuid          not null default auth.uid()
                            references auth.users (id) on delete cascade,
  occurred_at timestamptz   not null default now(),
  kind        text          not null check (kind in ('income', 'expense')),
  amount      numeric(14,2) not null check (amount >= 0),
  category    text,
  note        text
);

create index transactions_user_occurred_idx
  on public.transactions (user_id, occurred_at desc);

alter table public.transactions enable row level security;

create policy "owners read own rows" on public.transactions
  for select to authenticated using (auth.uid() = user_id);

create policy "owners insert own rows" on public.transactions
  for insert to authenticated with check (auth.uid() = user_id);

create policy "owners delete own rows" on public.transactions
  for delete to authenticated using (auth.uid() = user_id);

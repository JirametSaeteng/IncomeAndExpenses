create extension if not exists pgcrypto with schema extensions;

create table if not exists public.user_settings (
  user_id    uuid primary key
             references auth.users (id) on delete cascade,
  -- bcrypt digest via pgcrypto. Never selected by the client: the column is
  -- readable only through verify_pin(), and `has_pin` exposes presence alone.
  pin_hash   text,
  updated_at timestamptz not null default now()
);

alter table public.user_settings enable row level security;

create policy "owners read own settings" on public.user_settings
  for select to authenticated using (auth.uid() = user_id);

create policy "owners insert own settings" on public.user_settings
  for insert to authenticated with check (auth.uid() = user_id);

create policy "owners update own settings" on public.user_settings
  for update to authenticated using (auth.uid() = user_id)
                                with check (auth.uid() = user_id);

-- Table-level grants are checked before RLS; without these every query 42501s.
-- `pin_hash` is deliberately excluded from the SELECT grant so a compromised
-- client cannot read the digest back and brute-force it offline.
grant select (user_id, updated_at) on public.user_settings to authenticated;
grant insert, update on public.user_settings to authenticated;

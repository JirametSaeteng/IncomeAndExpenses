-- All four are SECURITY DEFINER so they can touch pin_hash, which the
-- `authenticated` role has no column grant for. Because DEFINER bypasses RLS,
-- each one filters on auth.uid() explicitly -- that check is the only thing
-- scoping these to the caller.
-- search_path is pinned so a caller-controlled path cannot shadow `crypt`.

create or replace function public.has_pin()
returns boolean
language sql
stable
security definer
set search_path = public, extensions, pg_temp
as $$
  select exists (
    select 1 from public.user_settings
    where user_id = auth.uid() and pin_hash is not null
  );
$$;

create or replace function public.set_pin(new_pin text)
returns void
language plpgsql
security definer
set search_path = public, extensions, pg_temp
as $$
begin
  if auth.uid() is null then
    raise exception 'not authenticated' using errcode = '28000';
  end if;

  if new_pin !~ '^[0-9]{4,8}$' then
    raise exception 'PIN must be 4 to 8 digits' using errcode = '22023';
  end if;

  insert into public.user_settings (user_id, pin_hash, updated_at)
  values (auth.uid(), extensions.crypt(new_pin, extensions.gen_salt('bf', 10)), now())
  on conflict (user_id) do update
    set pin_hash = excluded.pin_hash, updated_at = now();
end;
$$;

create or replace function public.clear_pin()
returns void
language plpgsql
security definer
set search_path = public, extensions, pg_temp
as $$
begin
  if auth.uid() is null then
    raise exception 'not authenticated' using errcode = '28000';
  end if;

  update public.user_settings
     set pin_hash = null, updated_at = now()
   where user_id = auth.uid();
end;
$$;

-- Returns false rather than raising on a wrong PIN: a mismatch is an expected
-- outcome, not an error. Returns false when no PIN is set, so a caller cannot
-- use "no PIN" to satisfy a verification prompt.
create or replace function public.verify_pin(candidate text)
returns boolean
language plpgsql
stable
security definer
set search_path = public, extensions, pg_temp
as $$
declare
  stored text;
begin
  if auth.uid() is null then
    return false;
  end if;

  select pin_hash into stored
    from public.user_settings
   where user_id = auth.uid();

  if stored is null then
    return false;
  end if;

  return stored = extensions.crypt(candidate, stored);
end;
$$;

revoke all on function public.has_pin()            from public, anon;
revoke all on function public.set_pin(text)        from public, anon;
revoke all on function public.clear_pin()          from public, anon;
revoke all on function public.verify_pin(text)     from public, anon;

grant execute on function public.has_pin()         to authenticated;
grant execute on function public.set_pin(text)     to authenticated;
grant execute on function public.clear_pin()       to authenticated;
grant execute on function public.verify_pin(text)  to authenticated;

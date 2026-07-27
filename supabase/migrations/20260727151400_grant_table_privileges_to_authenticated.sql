-- RLS policies are only consulted after table-level grants pass. Without these
-- the app authenticates fine and then fails every query with 42501.
-- Deliberately NOT granted to `anon`: unauthenticated users get nothing.
grant select, insert, delete on public.transactions to authenticated;

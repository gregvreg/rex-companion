-- REx: Reincarnated Companion v2.0 — Supabase Schema & Row Level Security
-- Paste this entire script into your Supabase Dashboard -> SQL Editor -> Run.

-- 1. Public player profiles (searchable by username, stores collection keys for 1-click friend comparison)
create table if not exists public.profiles (
    id uuid primary key references auth.users(id) on delete cascade,
    username text not null,
    display_name text not null default 'Explorer',
    completed_keys text[] not null default '{}',
    completed_count integer not null default 0,
    total_count integer not null default 0,
    rarest_drop text not null default '',
    updated_at timestamptz not null default now()
);

create unique index if not exists profiles_username_lower_uidx
    on public.profiles (lower(username));

-- 2. Private cloud saves (strictly owner-only!)
create table if not exists public.cloud_saves (
    user_id uuid primary key references auth.users(id) on delete cascade,
    save_json jsonb not null default '{}'::jsonb,
    updated_at timestamptz not null default now()
);

-- 3. Friendships (pending & accepted)
create table if not exists public.friendships (
    id uuid primary key default gen_random_uuid(),
    requester_id uuid not null references public.profiles(id) on delete cascade,
    addressee_id uuid not null references public.profiles(id) on delete cascade,
    status text not null default 'pending' check (status in ('pending', 'accepted')),
    created_at timestamptz not null default now(),
    constraint friendships_no_self check (requester_id <> addressee_id)
);

create unique index if not exists friendships_pair_uidx
    on public.friendships (least(requester_id, addressee_id), greatest(requester_id, addressee_id));

-- 4. Chat messages (recipient_id IS NULL => Global Chat, otherwise Direct Message)
create table if not exists public.messages (
    id uuid primary key default gen_random_uuid(),
    sender_id uuid not null references public.profiles(id) on delete cascade,
    sender_name text not null default 'Explorer',
    recipient_id uuid references public.profiles(id) on delete cascade,
    body text not null check (char_length(body) between 1 and 1000),
    created_at timestamptz not null default now()
);

create index if not exists messages_created_at_idx on public.messages (created_at desc);

-- 5. Group Tracker drops
create table if not exists public.group_drops (
    id text primary key,
    user_id uuid not null references public.profiles(id) on delete cascade,
    username text not null default 'Explorer',
    ore_name text not null,
    ore_key text not null default '',
    world text not null default '',
    tier text not null default '',
    variant text not null default 'Normal',
    rarity_text text not null default '',
    rarity_value double precision not null default 0,
    blocks_mined bigint,
    event text not null default '',
    dropped_at text not null default '',
    created_at timestamptz not null default now()
);

create index if not exists group_drops_created_idx on public.group_drops (created_at desc);

-- ============================================================================
-- Row Level Security (RLS)
-- ============================================================================

alter table public.profiles enable row level security;
alter table public.cloud_saves enable row level security;
alter table public.friendships enable row level security;
alter table public.messages enable row level security;
alter table public.group_drops enable row level security;

-- Profiles: authenticated users can view profiles; only owner can insert/update
drop policy if exists "profiles_select_auth" on public.profiles;
create policy "profiles_select_auth" on public.profiles
    for select to authenticated using (true);

drop policy if exists "profiles_insert_own" on public.profiles;
create policy "profiles_insert_own" on public.profiles
    for insert to authenticated with check (auth.uid() = id);

drop policy if exists "profiles_update_own" on public.profiles;
create policy "profiles_update_own" on public.profiles
    for update to authenticated using (auth.uid() = id) with check (auth.uid() = id);

-- Cloud saves: strictly private to owner
drop policy if exists "cloud_saves_select_own" on public.cloud_saves;
create policy "cloud_saves_select_own" on public.cloud_saves
    for select to authenticated using (auth.uid() = user_id);

drop policy if exists "cloud_saves_insert_own" on public.cloud_saves;
create policy "cloud_saves_insert_own" on public.cloud_saves
    for insert to authenticated with check (auth.uid() = user_id);

drop policy if exists "cloud_saves_update_own" on public.cloud_saves;
create policy "cloud_saves_update_own" on public.cloud_saves
    for update to authenticated using (auth.uid() = user_id) with check (auth.uid() = user_id);

-- Friendships: visible to participants; requester creates; addressee accepts; either can remove
drop policy if exists "friendships_select_own" on public.friendships;
create policy "friendships_select_own" on public.friendships
    for select to authenticated using (auth.uid() = requester_id or auth.uid() = addressee_id);

drop policy if exists "friendships_insert_own" on public.friendships;
create policy "friendships_insert_own" on public.friendships
    for insert to authenticated with check (auth.uid() = requester_id and requester_id <> addressee_id);

drop policy if exists "friendships_update_addressee" on public.friendships;
create policy "friendships_update_addressee" on public.friendships
    for update to authenticated using (auth.uid() = addressee_id) with check (auth.uid() = addressee_id);

drop policy if exists "friendships_delete_own" on public.friendships;
create policy "friendships_delete_own" on public.friendships
    for delete to authenticated using (auth.uid() = requester_id or auth.uid() = addressee_id);

-- Messages: global messages or DMs involving the user
drop policy if exists "messages_select_visible" on public.messages;
create policy "messages_select_visible" on public.messages
    for select to authenticated using (
        recipient_id is null or auth.uid() = sender_id or auth.uid() = recipient_id
    );

drop policy if exists "messages_insert_own" on public.messages;
create policy "messages_insert_own" on public.messages
    for insert to authenticated with check (auth.uid() = sender_id);

drop policy if exists "messages_delete_own" on public.messages;
create policy "messages_delete_own" on public.messages
    for delete to authenticated using (auth.uid() = sender_id);

-- Group drops: readable by authenticated users; owner manages their own drops
drop policy if exists "group_drops_select_auth" on public.group_drops;
create policy "group_drops_select_auth" on public.group_drops
    for select to authenticated using (true);

drop policy if exists "group_drops_insert_own" on public.group_drops;
create policy "group_drops_insert_own" on public.group_drops
    for insert to authenticated with check (auth.uid() = user_id);

drop policy if exists "group_drops_update_own" on public.group_drops;
create policy "group_drops_update_own" on public.group_drops
    for update to authenticated using (auth.uid() = user_id) with check (auth.uid() = user_id);

drop policy if exists "group_drops_delete_own" on public.group_drops;
create policy "group_drops_delete_own" on public.group_drops
    for delete to authenticated using (auth.uid() = user_id);

-- 6. Layer Bomb multiplayer rooms (turn-based Word Bomb for REx layers)
create table if not exists public.bomb_rooms (
    code text primary key,
    host_id uuid not null references public.profiles(id) on delete cascade,
    status text not null default 'lobby' check (status in ('lobby', 'playing', 'finished')),
    state_json jsonb not null default '{}'::jsonb,
    updated_at timestamptz not null default now()
);

alter table public.bomb_rooms enable row level security;

drop policy if exists "bomb_rooms_select_auth" on public.bomb_rooms;
create policy "bomb_rooms_select_auth" on public.bomb_rooms
    for select to authenticated using (true);
drop policy if exists "bomb_rooms_insert_auth" on public.bomb_rooms;
create policy "bomb_rooms_insert_auth" on public.bomb_rooms
    for insert to authenticated with check (auth.uid() = host_id);
drop policy if exists "bomb_rooms_update_auth" on public.bomb_rooms;
create policy "bomb_rooms_update_auth" on public.bomb_rooms
    for update to authenticated using (true) with check (true);
drop policy if exists "bomb_rooms_delete_host" on public.bomb_rooms;
create policy "bomb_rooms_delete_host" on public.bomb_rooms
    for delete to authenticated using (auth.uid() = host_id);

-- 7. v2.2.0 Profile extensions (Leaderboards, Online Presence & Community Titles)
alter table public.profiles add column if not exists globals_count integer not null default 0;
alter table public.profiles add column if not exists rarest_value double precision not null default 0;
alter table public.profiles add column if not exists blocks_mined bigint not null default 0;
alter table public.profiles add column if not exists bomb_solo_best integer not null default 0;
alter table public.profiles add column if not exists bomb_multi_wins integer not null default 0;
alter table public.profiles add column if not exists activity text not null default '';
alter table public.profiles add column if not exists last_seen_at timestamptz not null default now();
alter table public.profiles add column if not exists active_title text not null default '';

-- 7b. v2.4.0 Profile extensions (Avatar PP, Profile Theme & Favorite Ores)
alter table public.profiles add column if not exists avatar_url text not null default '';
alter table public.profiles add column if not exists profile_theme text not null default 'cobalt';
alter table public.profiles add column if not exists favorite_ores text[] not null default '{}';
alter table public.profiles add column if not exists bio text not null default '';

-- 8. Drop reactions for Global Track & Group Tracker
create table if not exists public.drop_reactions (
    drop_id text not null,
    user_id uuid not null references public.profiles(id) on delete cascade,
    emoji text not null,
    created_at timestamptz not null default now(),
    primary key (drop_id, user_id, emoji)
);

alter table public.drop_reactions enable row level security;

drop policy if exists "drop_reactions_select_auth" on public.drop_reactions;
create policy "drop_reactions_select_auth" on public.drop_reactions
    for select to authenticated using (true);
drop policy if exists "drop_reactions_insert_own" on public.drop_reactions;
create policy "drop_reactions_insert_own" on public.drop_reactions
    for insert to authenticated with check (auth.uid() = user_id);
drop policy if exists "drop_reactions_delete_own" on public.drop_reactions;
create policy "drop_reactions_delete_own" on public.drop_reactions
    for delete to authenticated using (auth.uid() = user_id);

-- 9. 1v1 Online Quiz Race Duel rooms
create table if not exists public.duel_rooms (
    code text primary key,
    host_id uuid not null references public.profiles(id) on delete cascade,
    status text not null default 'lobby' check (status in ('lobby', 'playing', 'finished')),
    state_json jsonb not null default '{}'::jsonb,
    updated_at timestamptz not null default now()
);

alter table public.duel_rooms enable row level security;

drop policy if exists "duel_rooms_select_auth" on public.duel_rooms;
create policy "duel_rooms_select_auth" on public.duel_rooms
    for select to authenticated using (true);
drop policy if exists "duel_rooms_insert_auth" on public.duel_rooms;
create policy "duel_rooms_insert_auth" on public.duel_rooms
    for insert to authenticated with check (auth.uid() = host_id);
drop policy if exists "duel_rooms_update_auth" on public.duel_rooms;
create policy "duel_rooms_update_auth" on public.duel_rooms
    for update to authenticated using (true) with check (true);
drop policy if exists "duel_rooms_delete_host" on public.duel_rooms;
create policy "duel_rooms_delete_host" on public.duel_rooms
    for delete to authenticated using (auth.uid() = host_id);

-- Grant table permissions to the authenticated role (RLS policies enforce per-row access)
grant usage on schema public to authenticated;
grant select, insert, update, delete on table public.profiles to authenticated;
grant select, insert, update, delete on table public.cloud_saves to authenticated;
grant select, insert, update, delete on table public.friendships to authenticated;
grant select, insert, update, delete on table public.messages to authenticated;
grant select, insert, update, delete on table public.group_drops to authenticated;
grant select, insert, update, delete on table public.bomb_rooms to authenticated;
grant select, insert, update, delete on table public.drop_reactions to authenticated;
grant select, insert, update, delete on table public.duel_rooms to authenticated;

-- Force Supabase PostgREST API to reload schema cache immediately
notify pgrst, 'reload schema';

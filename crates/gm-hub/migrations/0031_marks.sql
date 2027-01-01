-- What an operator's command has done once and must not do again (HUB.md 3.11, 2026-12-27):
-- `places_retired:<zone>` is written when the saved places of a zone whose map is retired are
-- cleared (`gm-hub --retire-places ZONE`, the switch-over's), so that a second run clears
-- nothing that the land served under the same id has saved since.
create table hub_marks (
    key text primary key,
    at  timestamptz not null default now()
);

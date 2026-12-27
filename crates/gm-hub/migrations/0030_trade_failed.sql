alter table trades add column failed text check (failed in ('coin', 'room', 'gone', 'limit'));
alter table trades add column failed_version integer;

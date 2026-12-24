-- A bot is an account an operator marked (HUB.md 2.1, 2026-12-24), whatever it is called:
-- `gm-hub --bot-accounts` on the database's machine sets this and nothing else does. A
-- marked account is made presets, is given the journey by the stack that runs it, is owed
-- no starter kit, and logs in from this machine only.
alter table accounts add column bot boolean not null default false;

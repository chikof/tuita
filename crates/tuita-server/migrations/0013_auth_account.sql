-- Central auth mode: the snowflake id of the account at the central account service that owns
-- this profile.
-- Null for every profile of a local-mode instance. Several profiles may share one account.
alter table users add column auth_account_id bigint null;
create index users_auth_account on users (auth_account_id);

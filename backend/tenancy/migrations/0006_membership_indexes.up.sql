-- listing a domain's members read the whole table; the primary key already starts with account_id
create index memberships_domain_id_idx on memberships (domain_id);
drop index memberships_account_id_idx;

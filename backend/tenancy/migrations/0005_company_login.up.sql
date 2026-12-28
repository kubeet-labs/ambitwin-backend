-- company-login: the sign-in server brings people in, nobody joins by themselves
alter table domains drop constraint domains_join_policy_check;
alter table domains add constraint domains_join_policy_check
  check (join_policy in ('open-via-idp', 'company-login', 'invite-only'));

-- private and open is what provisioner created for an organization with its own login
update domains set join_policy = 'company-login'
  where join_policy = 'open-via-idp' and not is_public;

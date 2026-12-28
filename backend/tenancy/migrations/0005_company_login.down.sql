-- back to invite-only, not open: going back must not let strangers in
update domains set join_policy = 'invite-only' where join_policy = 'company-login';
alter table domains drop constraint domains_join_policy_check;
alter table domains add constraint domains_join_policy_check
  check (join_policy in ('open-via-idp', 'invite-only'));

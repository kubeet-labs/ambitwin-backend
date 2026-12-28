use std::collections::BTreeSet;

use auth_policy_rust::authorize;

use crate::domain::identity::GatewayClaims;
use crate::domain::{Building, DomainError};

fn is_subject_in(claims: &GatewayClaims, subjects: &[&str]) -> bool {
    claims
        .payload
        .sub
        .as_deref()
        .is_some_and(|sub| subjects.contains(&sub))
}

/// Internal callers that look up any building's owners: notification routes an alert to every one.
const OWNER_RESOLVERS: &[&str] = &["system:notification-service"];

pub fn resolves_any_owner(claims: &GatewayClaims) -> bool {
    is_subject_in(claims, OWNER_RESOLVERS)
}

pub fn is_member_of(claims: &GatewayClaims, domain: &str) -> bool {
    authorize(&claims.payload, "Read", domain)
}

/// Forbidden unless the caller is a member of one of the building's domains.
pub fn require_read(claims: &GatewayClaims, building: &Building) -> Result<(), DomainError> {
    let allowed = building
        .domains
        .iter()
        .any(|domain| is_member_of(claims, domain));
    allowed.then_some(()).ok_or_else(|| {
        DomainError::Forbidden("Requires membership in one of this building's domains".to_string())
    })
}

/// Forbidden unless the caller has an editing role in one of the building's domains.
pub fn require_edit(claims: &GatewayClaims, building: &Building) -> Result<(), DomainError> {
    let allowed = building
        .domains
        .iter()
        .any(|domain| authorize(&claims.payload, "Edit", domain));
    allowed.then_some(()).ok_or_else(|| {
        DomainError::Forbidden(
            "Requires an editing role in one of this building's domains".to_string(),
        )
    })
}

/// A domain joins or leaves a building only by someone who edits in it, and one must remain.
pub fn can_change_domains(claims: &GatewayClaims, from: &[String], to: &[String]) -> bool {
    let from: BTreeSet<_> = from.iter().collect();
    let to: BTreeSet<_> = to.iter().collect();
    !to.is_empty()
        && from
            .symmetric_difference(&to)
            .all(|domain| authorize(&claims.payload, "Edit", domain))
}

pub fn filter_readable_domains_from_memberships(
    requested: &[String],
    claims: &GatewayClaims,
) -> Vec<String> {
    requested
        .iter()
        .filter(|domain| authorize(&claims.payload, "Read", domain))
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::service::fakes::claims_with;

    #[test]
    fn is_member_of_allows_any_role_in_the_domain() {
        let claims = claims_with(vec![("eng", "standard_customer")]);
        assert!(is_member_of(&claims, "eng"));
        assert!(!is_member_of(&claims, "other"));
    }

    fn owned_by(domains: &[&str]) -> Building {
        Building {
            id: "b1".to_string(),
            name: "b1".to_string(),
            rooms: vec![],
            domains: domains.iter().map(|domain| domain.to_string()).collect(),
        }
    }

    #[test]
    fn require_edit_needs_business_staff_or_higher_in_any_of_the_buildings_domains() {
        let building = owned_by(&["other", "eng"]);
        let staff = claims_with(vec![("eng", "business_staff")]);
        assert!(require_edit(&staff, &building).is_ok());

        let customer = claims_with(vec![("eng", "standard_customer")]);
        assert!(matches!(
            require_edit(&customer, &building),
            Err(DomainError::Forbidden(_))
        ));
    }

    #[test]
    fn require_read_needs_one_shared_domain() {
        let building = owned_by(&["eng", "ops"]);
        let member = claims_with(vec![("ops", "standard_customer")]);
        assert!(require_read(&member, &building).is_ok());

        let outsider = claims_with(vec![("other", "business_admin")]);
        assert!(require_read(&outsider, &building).is_err());

        let platform_admin = claims_with(vec![("other", "admin")]);
        assert!(
            require_read(&platform_admin, &building).is_err(),
            "a platform admin is not a member of every domain"
        );
    }

    #[test]
    fn can_change_domains_needs_an_editing_role_in_each_that_joins_or_leaves() {
        let staff = claims_with(vec![
            ("eng", "business_staff"),
            ("ops", "standard_customer"),
        ]);
        let [none, eng, ops, both] = [&[][..], &["eng"], &["ops"], &["eng", "ops"]]
            .map(|domains| domains.iter().map(|d| d.to_string()).collect::<Vec<_>>());

        for (from, to) in [(&none, &eng), (&ops, &both), (&both, &ops), (&both, &both)] {
            assert!(can_change_domains(&staff, from, to), "{from:?} to {to:?}");
        }
        for (from, to) in [(&none, &both), (&eng, &both), (&both, &eng), (&eng, &none)] {
            assert!(!can_change_domains(&staff, from, to), "{from:?} to {to:?}");
        }
    }

    #[test]
    fn scope_to_memberships_drops_domains_the_caller_cannot_read() {
        let claims = claims_with(vec![("eng", "standard_customer")]);
        let scoped = filter_readable_domains_from_memberships(
            &["eng".to_string(), "other".to_string()],
            &claims,
        );
        assert_eq!(scoped, vec!["eng".to_string()]);
    }

    #[test]
    fn unrecognized_role_is_ignored_not_treated_as_a_wildcard_grant() {
        let claims = claims_with(vec![("eng", "some_future_role")]);
        assert!(!is_member_of(&claims, "eng"));
    }
}

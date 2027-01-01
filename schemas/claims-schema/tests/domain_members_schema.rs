use serde_json::Value;

// claims-gateway (Go) and the frontend exchange this; no Rust type owns it, so the identity crate hosts the check.
#[test]
fn the_page_the_fixture_records_matches_the_schema() {
    let fixture: Value =
        serde_json::from_str(include_str!("../../fixtures/domain-members.json")).unwrap();
    let schema: Value =
        serde_json::from_str(include_str!("../../json/domain-members.schema.json")).unwrap();
    jsonschema::validate(&schema, &fixture["page"]).unwrap();
}

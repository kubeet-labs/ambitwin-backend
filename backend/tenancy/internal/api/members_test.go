package api_test

import (
	"context"
	"net/http"
	"net/http/httptest"
	"strings"
	"testing"

	"github.com/NickGhignatti/ambitwin/server/tenancy/internal/store"
)

func TestInternalMembers_ListsOnlyTheDomainsCurrentMembers(t *testing.T) {
	r, fake := newTestServer(t)
	ctx := context.Background()
	for _, seed := range []store.Membership{
		{AccountID: admin, DomainName: "acme.example", Role: "business_admin"},
		{AccountID: member, DomainName: "acme.example", Role: "standard_customer"},
		{AccountID: outsider, DomainName: "other.example", Role: "business_admin"},
	} {
		domain, err := fake.DomainByName(ctx, seed.DomainName)
		if err != nil {
			domain, _ = fake.CreateDomain(ctx, store.Domain{Name: seed.DomainName})
		}
		seed.DomainID = domain.ID
		_ = fake.UpsertMembership(ctx, seed)
	}
	members := func(domain string) *httptest.ResponseRecorder {
		rec := httptest.NewRecorder()
		r.ServeHTTP(rec, signedInternalRequest(t, http.MethodGet, "/internal/members?domain="+domain, nil))
		return rec
	}

	rec := members("acme.example")
	body := rec.Body.String()
	if rec.Code != http.StatusOK || !strings.Contains(body, admin) || !strings.Contains(body, member) || strings.Contains(body, outsider) {
		t.Fatalf("got %d %s, want the two members of acme.example", rec.Code, body)
	}

	acme, _ := fake.DomainByName(ctx, "acme.example")
	_ = fake.DeleteMembership(ctx, admin, acme.ID)
	_ = fake.DeleteMembership(ctx, member, acme.ID)
	if rec := members("acme.example"); strings.TrimSpace(rec.Body.String()) != "[]" {
		t.Fatalf("got %s, want an empty list once everyone left", rec.Body.String())
	}
	// a 404 would make the caller treat one stale domain as an outage
	if rec := members("missing.example"); rec.Code != http.StatusOK || strings.TrimSpace(rec.Body.String()) != "[]" {
		t.Fatalf("got %d %s, want an empty list for an unknown domain", rec.Code, rec.Body.String())
	}
}

func TestInternalMembers_NeedsASignature(t *testing.T) {
	r, _ := newTestServer(t)
	rec := httptest.NewRecorder()
	r.ServeHTTP(rec, httptest.NewRequest(http.MethodGet, "/internal/members?domain=acme.example", nil))
	if rec.Code != http.StatusForbidden {
		t.Fatalf("got %d, want 403", rec.Code)
	}
}

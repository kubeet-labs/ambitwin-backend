package api_test

import (
	"context"
	"encoding/json"
	"fmt"
	"net/http"
	"net/http/httptest"
	"strings"
	"testing"
	"time"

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
	for _, path := range []string{"/internal/members?domain=acme.example", "/internal/members-page?domain=acme.example&actorId=" + admin + "&offset=0"} {
		rec := httptest.NewRecorder()
		r.ServeHTTP(rec, httptest.NewRequest(http.MethodGet, path, nil))
		if rec.Code != http.StatusForbidden {
			t.Fatalf("%s: got %d, want 403", path, rec.Code)
		}
	}
}

func TestInternalMembersPage_CutsTheListOldestFirst(t *testing.T) {
	r, fake := newTestServer(t)
	ctx := context.Background()
	acme, _ := fake.CreateDomain(ctx, store.Domain{Name: "acme.example"})
	firstDay := time.Date(2026, 1, 1, 9, 0, 0, 0, time.UTC)
	_ = fake.UpsertMembership(ctx, store.Membership{AccountID: admin, DomainID: acme.ID, DomainName: acme.Name, Role: "business_admin", JoinedAt: firstDay})
	for day := 1; day <= 50; day++ {
		_ = fake.UpsertMembership(ctx, store.Membership{
			AccountID: fmt.Sprintf("00000000-0000-0000-0000-%012d", day), DomainID: acme.ID, DomainName: acme.Name,
			Role: "standard_customer", JoinedAt: firstDay.AddDate(0, 0, day),
		})
	}

	type page struct {
		Members []struct {
			AccountID, Role string
			JoinedAt        time.Time
		}
		HasMore bool
	}
	read := func(offset string) (got page) {
		rec := do(r, signedInternalRequest(t, http.MethodGet, "/internal/members-page?domain=acme.example&actorId="+admin+"&offset="+offset, nil))
		if err := json.Unmarshal(rec.Body.Bytes(), &got); rec.Code != http.StatusOK || err != nil {
			t.Fatalf("offset %s: got %d %s", offset, rec.Code, rec.Body.String())
		}
		return got
	}

	first := read("0")
	if len(first.Members) != 50 || !first.HasMore {
		t.Fatalf("first page: got %d members, hasMore %v, want 50 and more to come", len(first.Members), first.HasMore)
	}
	if oldest := first.Members[0]; oldest.AccountID != admin || oldest.Role != "business_admin" || !oldest.JoinedAt.Equal(firstDay) {
		t.Fatalf("got %+v first, want the oldest member", oldest)
	}
	if last := read("50"); len(last.Members) != 1 || last.HasMore || last.Members[0].AccountID != "00000000-0000-0000-0000-000000000050" {
		t.Fatalf("last page: got %+v", last)
	}
	if past := read("500"); past.Members == nil || len(past.Members) != 0 || past.HasMore {
		t.Fatalf("past the end: got %+v, want an empty list", past)
	}
}

func TestInternalMembersPage_OnlyForSomeoneWhoManagesTheDomainNow(t *testing.T) {
	r, fake := newTestServer(t)
	ctx := context.Background()
	acme, _ := fake.CreateDomain(ctx, store.Domain{Name: "acme.example"})
	other, _ := fake.CreateDomain(ctx, store.Domain{Name: "other.example"})
	_ = fake.UpsertMembership(ctx, store.Membership{AccountID: member, DomainID: acme.ID, DomainName: acme.Name, Role: "business_staff"})
	_ = fake.UpsertMembership(ctx, store.Membership{AccountID: outsider, DomainID: other.ID, DomainName: other.Name, Role: "admin"})

	for name, c := range map[string]struct {
		query string
		want  int
	}{
		"a plain member":               {"domain=acme.example&offset=0&actorId=" + member, http.StatusForbidden},
		"a manager of another domain":  {"domain=acme.example&offset=0&actorId=" + outsider, http.StatusForbidden},
		"a domain that does not exist": {"domain=missing.example&offset=0&actorId=" + outsider, http.StatusForbidden},
		"no actor":                     {"domain=other.example&offset=0", http.StatusBadRequest},
		"a negative offset":            {"domain=other.example&offset=-1&actorId=" + outsider, http.StatusBadRequest},
		"an offset that is no number":  {"domain=other.example&offset=x&actorId=" + outsider, http.StatusBadRequest},
	} {
		if rec := do(r, signedInternalRequest(t, http.MethodGet, "/internal/members-page?"+c.query, nil)); rec.Code != c.want {
			t.Errorf("%s: got %d %s, want %d", name, rec.Code, rec.Body.String(), c.want)
		}
	}
}

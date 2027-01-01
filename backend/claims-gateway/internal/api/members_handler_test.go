package api_test

import (
	"crypto/rand"
	"crypto/rsa"
	"encoding/json"
	"errors"
	"net/http"
	"net/http/httptest"
	"os"
	"reflect"
	"testing"
	"time"

	"github.com/NickGhignatti/ambitwin/server/claims-gateway/internal/api"
	"github.com/NickGhignatti/ambitwin/server/claims-gateway/internal/service"
)

const (
	ada  = "3f2c1d0e-4b5a-4c6d-8e7f-9a0b1c2d3e4f"
	gone = "7c9e6679-7425-40de-944b-e07fc1f90ae7"
)

func getMembers(t *testing.T, tenancy *fakeTenancy, reader *fakeProfileReader, path string) *httptest.ResponseRecorder {
	t.Helper()
	key, _ := rsa.GenerateKey(rand.Reader, 2048)
	gw := service.New(&fakeVerifier{}, tenancy, fakeSigner{}, fakeKeycloak{fakeProfileReader: reader}, time.Hour)
	rec := httptest.NewRecorder()
	api.Mount(gw, testKeySet, realKeyfunc(t, &key.PublicKey), issuer).
		ServeHTTP(rec, authedRequest(t, http.MethodGet, path, "", key))
	return rec
}

func TestMembers_AnswersTheFixture(t *testing.T) {
	raw, err := os.ReadFile("../../../../schemas/fixtures/domain-members.json")
	if err != nil {
		t.Fatalf("reading fixture: %v", err)
	}
	var fixture struct{ Page any }
	_ = json.Unmarshal(raw, &fixture)

	tenancy := &fakeTenancy{members: service.MembersPage{HasMore: true, Members: []service.Member{
		{AccountID: ada, Role: "business_admin", JoinedAt: time.Date(2026, 9, 14, 13, 20, 0, 123456000, time.UTC)},
		{AccountID: gone, Role: "standard_customer", JoinedAt: time.Date(2026, 10, 2, 8, 5, 0, 0, time.UTC)},
	}}}
	reader := &fakeProfileReader{people: map[string]service.Person{ada: {Name: "Ada Lovelace", Email: "ada@acme.io"}}}
	rec := getMembers(t, tenancy, reader, "/domains/acme.example/members?offset=50")

	var got any
	_ = json.Unmarshal(rec.Body.Bytes(), &got)
	if rec.Code != http.StatusOK || !reflect.DeepEqual(got, fixture.Page) {
		t.Fatalf("got %d %s, want the fixture's page", rec.Code, rec.Body.String())
	}
	if tenancy.gotMembers != "acc-1 acme.example 50" {
		t.Fatalf("asked tenancy for %q, want the signed-in caller, the domain and the offset", tenancy.gotMembers)
	}
}

func TestMembers_StartsAtTheFirstPageAndNeverAsksKeycloakAboutNobody(t *testing.T) {
	tenancy := &fakeTenancy{members: service.MembersPage{Members: []service.Member{}}}
	rec := getMembers(t, tenancy, &fakeProfileReader{err: errors.New("must not be called")}, "/domains/acme/members")
	if rec.Code != http.StatusOK || tenancy.gotMembers != "acc-1 acme 0" {
		t.Fatalf("got %d %s after asking for %q", rec.Code, rec.Body.String(), tenancy.gotMembers)
	}
}

func TestMembers_Refusals(t *testing.T) {
	onePerson := service.MembersPage{Members: []service.Member{{AccountID: ada}}}
	for name, c := range map[string]struct {
		tenancy *fakeTenancy
		reader  *fakeProfileReader
		path    string
		want    int
	}{
		"not a manager of the domain": {&fakeTenancy{membersErr: service.ErrNotDomainManager}, &fakeProfileReader{}, "/domains/acme/members", http.StatusForbidden},
		"tenancy is down":             {&fakeTenancy{membersErr: errors.New("refused")}, &fakeProfileReader{}, "/domains/acme/members", http.StatusServiceUnavailable},
		"Keycloak is down":            {&fakeTenancy{members: onePerson}, &fakeProfileReader{err: errors.New("refused")}, "/domains/acme/members", http.StatusServiceUnavailable},
		"a negative offset":           {&fakeTenancy{}, &fakeProfileReader{}, "/domains/acme/members?offset=-1", http.StatusBadRequest},
		"an offset that is no number": {&fakeTenancy{}, &fakeProfileReader{}, "/domains/acme/members?offset=x", http.StatusBadRequest},
	} {
		if rec := getMembers(t, c.tenancy, c.reader, c.path); rec.Code != c.want {
			t.Errorf("%s: got %d %s, want %d", name, rec.Code, rec.Body.String(), c.want)
		}
	}
}

func TestMembers_RequiresAuthentication(t *testing.T) {
	gw, key := gatewayWithKeycloak(fakeKeycloak{})
	rec := httptest.NewRecorder()
	api.Mount(gw, testKeySet, realKeyfunc(t, &key.PublicKey), issuer).
		ServeHTTP(rec, httptest.NewRequest(http.MethodGet, "/domains/acme/members", nil))
	if rec.Code != http.StatusUnauthorized {
		t.Fatalf("got %d, want 401", rec.Code)
	}
}

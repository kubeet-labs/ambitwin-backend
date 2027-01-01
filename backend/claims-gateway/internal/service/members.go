package service

import (
	"context"
	"errors"
	"fmt"
	"time"
)

var ErrNotDomainManager = errors.New("not a manager of the domain")

// Member is one person in a domain. Name and Email are empty once the Keycloak account is gone.
type Member struct {
	AccountID string    `json:"accountId"`
	Name      string    `json:"name"`
	Email     string    `json:"email"`
	Role      string    `json:"role"`
	JoinedAt  time.Time `json:"joinedAt"`
}

type MembersPage struct {
	Members []Member `json:"members"`
	HasMore bool     `json:"hasMore"`
}

// Person is what Keycloak knows about a member.
type Person struct{ Name, Email string }

// Members joins a page of tenancy's memberships with the names and emails in Keycloak.
// tenancy decides if managerID may see it.
func (g *Gateway) Members(ctx context.Context, managerID, domain string, offset int) (MembersPage, error) {
	page, err := g.tenancy.MembersPage(ctx, managerID, domain, offset)
	if errors.Is(err, ErrNotDomainManager) {
		return MembersPage{}, err
	}
	if err != nil {
		return MembersPage{}, fmt.Errorf("%w: %v", ErrTenancyUnavailable, err)
	}
	if len(page.Members) == 0 {
		return page, nil
	}

	accountIDs := make([]string, len(page.Members))
	for i, member := range page.Members {
		accountIDs[i] = member.AccountID
	}
	people, err := g.keycloak.People(ctx, accountIDs)
	if err != nil {
		return MembersPage{}, keycloakError(err)
	}
	for i := range page.Members {
		person := people[page.Members[i].AccountID]
		page.Members[i].Name, page.Members[i].Email = person.Name, person.Email
	}
	return page, nil
}

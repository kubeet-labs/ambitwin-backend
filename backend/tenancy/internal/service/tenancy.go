package service

import (
	"cmp"
	"context"
	"crypto/rand"
	"encoding/hex"
	"errors"
	"slices"
	"sync"
	"time"

	authcontracts "github.com/NickGhignatti/ambitwin/server/auth-contracts"
	"github.com/NickGhignatti/ambitwin/server/tenancy/internal/store"
)

var (
	ErrDomainNotFound       = errors.New("domain not found")
	ErrInviteOnly           = errors.New("domain is invite-only")
	ErrDomainNameTaken      = errors.New("domain name is already taken")
	ErrInviteCodeInvalid    = store.ErrInviteCodeInvalid
	ErrLastAdminCannotLeave = errors.New("cannot remove the last admin of the domain")
	ErrMemberOutranksActor  = errors.New("member holds a higher role than you")
	ErrUnknownRole          = errors.New("unknown role")
	ErrUnknownJoinPolicy    = errors.New("unknown join policy")
	ErrRoleNotGrantable     = errors.New("role is above what this route may grant")
)

const inviteCodeLifetime = 7 * 24 * time.Hour

// claims-gateway puts every id of a page in one Keycloak URL, which has a length limit
const membersPageSize = 50

// grants stop at business_admin, the lowest manager role; admin comes only from the identity provider
const (
	inviteCeiling   = "business_admin"
	selfJoinCeiling = "standard_customer"
)

type Service struct {
	store store.Store
	// held from counting the managers to the write, or two leaving together each count the other
	// shortcut: works for one replica, lock the domain row in PostgreSQL before adding a second
	managers sync.Mutex
}

func New(s store.Store) *Service {
	return &Service{store: s}
}

type CreateDomainInput struct {
	Name        string
	DisplayName string
	JoinPolicy  string // "" defaults to "invite-only"
}

func (s *Service) CreateDomain(ctx context.Context, in CreateDomainInput) (store.Domain, error) {
	if existing, err := s.store.DomainByName(ctx, in.Name); err == nil {
		return existing, nil
	} else if !errors.Is(err, store.ErrNotFound) {
		return store.Domain{}, err
	}

	policy, err := joinPolicyOrDefault(in.JoinPolicy, false)
	if err != nil {
		return store.Domain{}, err
	}

	domain, err := s.store.CreateDomain(ctx, store.Domain{
		Name: in.Name, DisplayName: in.DisplayName, JoinPolicy: policy,
	})
	// a concurrent create won the race: answer 409, which provisioner counts as done
	if errors.Is(err, store.ErrAlreadyExists) {
		return store.Domain{}, ErrDomainNameTaken
	}
	return domain, err
}

type CreateOwnDomainInput struct {
	AccountID   string
	Name        string
	DisplayName string
	JoinPolicy  string // "" defaults to "invite-only" (or "open-via-idp" if IsPublic)
	IsPublic    bool   // whether the domain appears in the public "browse domains" listing
}

func (s *Service) CreateOwnDomain(ctx context.Context, in CreateOwnDomainInput) (store.Domain, error) {
	policy, err := joinPolicyOrDefault(in.JoinPolicy, in.IsPublic)
	if err != nil {
		return store.Domain{}, err
	}

	return s.createWithManager(ctx, in.AccountID, store.Domain{
		Name:        in.Name,
		DisplayName: in.DisplayName,
		JoinPolicy:  policy,
		IsPublic:    in.IsPublic,
	})
}

type CreateSubdomainInput struct {
	AccountID        string
	ParentDomainName string
	Name             string
	DisplayName      string
	JoinPolicy       string
	IsPublic         bool
}

func (s *Service) CreateSubdomain(ctx context.Context, in CreateSubdomainInput) (store.Domain, error) {
	parent, err := s.domainNamed(ctx, in.ParentDomainName)
	if err != nil {
		return store.Domain{}, err
	}
	policy, err := joinPolicyOrDefault(in.JoinPolicy, in.IsPublic)
	if err != nil {
		return store.Domain{}, err
	}

	return s.createWithManager(ctx, in.AccountID, store.Domain{
		Name:        in.Name,
		DisplayName: in.DisplayName,
		JoinPolicy:  policy,
		ParentID:    parent.ID,
		IsPublic:    in.IsPublic,
	})
}

// roles are not inherited from a parent, so every domain a person creates needs its own manager
func (s *Service) createWithManager(ctx context.Context, accountID string, domain store.Domain) (store.Domain, error) {
	creator := store.Membership{AccountID: accountID, Role: "business_admin", JoinedVia: "local"}

	d, err := s.store.CreateDomainWithAdmin(ctx, domain, creator)
	if errors.Is(err, store.ErrAlreadyExists) {
		return store.Domain{}, ErrDomainNameTaken
	}

	return d, err
}

// a public domain nobody can join would list a dead end, so public opens by default
func joinPolicyOrDefault(policy string, isPublic bool) (string, error) {
	switch policy {
	case "open-via-idp", "company-login", "invite-only":
		return policy, nil
	case "":
		if isPublic {
			return "open-via-idp", nil
		}
		return "invite-only", nil
	default:
		return "", ErrUnknownJoinPolicy
	}
}

func (s *Service) ListSubdomains(ctx context.Context, parentDomainName string) ([]store.Domain, error) {
	parent, err := s.domainNamed(ctx, parentDomainName)
	if err != nil {
		return nil, err
	}
	return s.store.SubdomainsOf(ctx, parent.ID)
}

func (s *Service) PublicDomains(ctx context.Context) ([]store.Domain, error) {
	return s.store.PublicDomains(ctx)
}

type CreateInviteCodeInput struct {
	DomainName string
	Role       string
	CreatedBy  string
}

func (s *Service) CreateInviteCode(ctx context.Context, in CreateInviteCodeInput) (store.InviteCode, error) {
	if err := checkGrantable(in.Role, inviteCeiling); err != nil {
		return store.InviteCode{}, err
	}
	d, err := s.domainNamed(ctx, in.DomainName)
	if err != nil {
		return store.InviteCode{}, err
	}

	code, err := generateInviteCode()
	if err != nil {
		return store.InviteCode{}, err
	}

	return s.store.CreateInviteCode(ctx, store.InviteCode{
		DomainID: d.ID, Code: code, Role: in.Role, CreatedBy: in.CreatedBy,
		ExpiresAt: time.Now().Add(inviteCodeLifetime),
	})
}

// RedeemInviteCode gives accountID the code's role. Every check runs before the code is
// spent, so a refused code stays usable; a member who already ranks higher keeps their role.
func (s *Service) RedeemInviteCode(ctx context.Context, code, accountID string) error {
	invite, err := s.store.InviteCode(ctx, code)
	if err != nil {
		return err
	}

	if err := checkGrantable(invite.Role, inviteCeiling); err != nil {
		return err
	}

	members, err := s.store.MembersOf(ctx, invite.DomainID)
	if err != nil {
		return err
	}

	return s.store.RedeemInviteCode(ctx, code, store.Membership{
		AccountID:  accountID,
		DomainID:   invite.DomainID,
		DomainName: invite.DomainName,
		Role:       higherRole(roleOf(members, accountID), invite.Role),
		JoinedVia:  "invite",
	})
}

func higherRole(currentRole, offeredRole string) string {
	if outranks(currentRole, offeredRole) {
		return currentRole
	}

	return offeredRole
}

func checkGrantable(role, ceiling string) error {
	weight, ok := authcontracts.RoleWeights[role]
	if !ok {
		return ErrUnknownRole
	}
	if weight > authcontracts.RoleWeights[ceiling] {
		return ErrRoleNotGrantable
	}
	return nil
}

func generateInviteCode() (string, error) {
	raw := make([]byte, 16)
	if _, err := rand.Read(raw); err != nil {
		return "", err
	}
	return hex.EncodeToString(raw), nil
}

type JoinInput struct {
	AccountID  string
	DomainName string
	Role       string
	ExternalID string
}

// Join adds a person the sign-in server vouches for. It trusts the role it is given.
func (s *Service) Join(ctx context.Context, in JoinInput) error {
	return s.joinUnder(ctx, in, "open-via-idp", "company-login")
}

func (s *Service) joinUnder(ctx context.Context, in JoinInput, acceptedPolicies ...string) error {
	d, err := s.domainNamed(ctx, in.DomainName)
	if err != nil {
		return err
	}
	if !slices.Contains(acceptedPolicies, d.JoinPolicy) {
		return ErrInviteOnly
	}
	return s.store.UpsertMembership(ctx, store.Membership{
		AccountID: in.AccountID, DomainID: d.ID, DomainName: d.Name,
		Role: in.Role, ExternalID: in.ExternalID, JoinedVia: "self-idp",
	})
}

// SelfJoin is the end-user join: the role is capped at standard_customer, and an
// empty one means that. Nobody joins a company-login domain by themselves.
func (s *Service) SelfJoin(ctx context.Context, in JoinInput) error {
	if in.Role == "" {
		in.Role = selfJoinCeiling
	}
	if err := checkGrantable(in.Role, selfJoinCeiling); err != nil {
		return err
	}
	_, members, err := s.domainMembers(ctx, in.DomainName)
	// a member who joins again keeps their role
	if err != nil || roleOf(members, in.AccountID) != "" {
		return err
	}
	return s.joinUnder(ctx, in, "open-via-idp")
}

type InviteInput struct {
	AccountID  string
	DomainName string
	Role       string
	ActorRole  string // the caller's own role in the domain
}

func (s *Service) Invite(ctx context.Context, in InviteInput) error {
	if err := checkGrantable(in.Role, inviteCeiling); err != nil {
		return err
	}
	s.managers.Lock()
	defer s.managers.Unlock()
	d, members, err := s.domainMembers(ctx, in.DomainName)
	if err != nil {
		return err
	}
	if outranks(roleOf(members, in.AccountID), in.ActorRole) {
		return ErrMemberOutranksActor
	}
	if !authcontracts.Can(in.Role, "business_admin") && isLastManager(members, in.AccountID) {
		return ErrLastAdminCannotLeave
	}
	return s.store.UpsertMembership(ctx, store.Membership{
		AccountID: in.AccountID, DomainID: d.ID, DomainName: d.Name,
		Role: in.Role, JoinedVia: "invite",
	})
}

func (s *Service) Leave(ctx context.Context, accountID, domainName string) error {
	s.managers.Lock()
	defer s.managers.Unlock()
	domain, members, err := s.domainMembers(ctx, domainName)
	if err != nil {
		return err
	}
	return s.removeMember(ctx, domain.ID, members, accountID)
}

// Remove takes another member out; nobody may remove a member who outranks them.
func (s *Service) Remove(ctx context.Context, actorRole, accountID, domainName string) error {
	s.managers.Lock()
	defer s.managers.Unlock()
	domain, members, err := s.domainMembers(ctx, domainName)
	if err != nil {
		return err
	}
	if outranks(roleOf(members, accountID), actorRole) {
		return ErrMemberOutranksActor
	}
	return s.removeMember(ctx, domain.ID, members, accountID)
}

// domainNamed turns a missing domain into ErrDomainNotFound, so callers answer 404, not 500.
func (s *Service) domainNamed(ctx context.Context, name string) (store.Domain, error) {
	domain, err := s.store.DomainByName(ctx, name)
	if errors.Is(err, store.ErrNotFound) {
		return store.Domain{}, ErrDomainNotFound
	}
	return domain, err
}

func (s *Service) domainMembers(ctx context.Context, domainName string) (store.Domain, []store.Membership, error) {
	d, err := s.domainNamed(ctx, domainName)
	if err != nil {
		return store.Domain{}, nil, err
	}
	members, err := s.store.MembersOf(ctx, d.ID)
	return d, members, err
}

func (s *Service) removeMember(ctx context.Context, domainID string, members []store.Membership, accountID string) error {
	if isLastManager(members, accountID) {
		return ErrLastAdminCannotLeave
	}
	return s.store.DeleteMembership(ctx, accountID, domainID)
}

func roleOf(members []store.Membership, accountID string) string {
	for _, m := range members {
		if m.AccountID == accountID {
			return m.Role
		}
	}
	return ""
}

func outranks(role, otherRole string) bool {
	return authcontracts.RoleWeights[role] > authcontracts.RoleWeights[otherRole]
}

func isLastManager(members []store.Membership, accountID string) bool {
	managers, isManager := 0, false
	for _, m := range members {
		if authcontracts.Can(m.Role, "business_admin") {
			managers++
			isManager = isManager || m.AccountID == accountID
		}
	}
	return isManager && managers <= 1
}

// MemberIDs lists the account ids that belong to the domain now; nobody belongs to an unknown one.
func (s *Service) MemberIDs(ctx context.Context, domainName string) ([]string, error) {
	_, members, err := s.domainMembers(ctx, domainName)
	if err != nil && !errors.Is(err, ErrDomainNotFound) {
		return nil, err
	}
	accountIDs := make([]string, len(members))
	for i, m := range members {
		accountIDs[i] = m.AccountID
	}
	return accountIDs, nil
}

// MembersPage lists the domain's members from offset on, oldest first, and says if others follow.
// shortcut: reads them all and cuts the page here, move the cut into SQL once a domain has thousands
func (s *Service) MembersPage(ctx context.Context, domainName string, offset int) (page []store.Membership, hasMore bool, err error) {
	_, members, err := s.domainMembers(ctx, domainName)
	if err != nil {
		return nil, false, err
	}
	slices.SortFunc(members, func(a, b store.Membership) int {
		return cmp.Or(a.JoinedAt.Compare(b.JoinedAt), cmp.Compare(a.AccountID, b.AccountID))
	})
	rest := members[min(offset, len(members)):]
	return rest[:min(membersPageSize, len(rest))], len(rest) > membersPageSize, nil
}

func (s *Service) MembershipsFor(ctx context.Context, accountID string) ([]authcontracts.Membership, error) {
	rows, err := s.store.MembershipsFor(ctx, accountID)
	if err != nil {
		return nil, err
	}
	out := make([]authcontracts.Membership, len(rows))
	for i, r := range rows {
		out[i] = authcontracts.Membership{Domain: r.DomainName, Role: r.Role, ExternalID: r.ExternalID}
	}
	return out, nil
}

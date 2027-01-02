package api

import (
	"encoding/json"
	"errors"
	"io"
	"log"
	"net/http"
	"regexp"
	"strconv"
	"time"

	"github.com/go-chi/chi/v5"

	authcontracts "github.com/NickGhignatti/ambitwin/server/auth-contracts"

	authmiddleware "github.com/NickGhignatti/ambitwin/server/auth-middleware"
	authpolicy "github.com/NickGhignatti/ambitwin/server/auth-policy"
	"github.com/NickGhignatti/ambitwin/server/tenancy/internal/service"
	"github.com/NickGhignatti/ambitwin/server/tenancy/internal/store"
)

type domainResponse struct {
	ID          string `json:"id"`
	Name        string `json:"name"`
	DisplayName string `json:"displayName"`
	JoinPolicy  string `json:"joinPolicy"`
	ParentID    string `json:"parentId,omitempty"`
	IsPublic    bool   `json:"isPublic"`
	MemberCount int    `json:"memberCount,omitempty"`
}

type createDomainRequest struct {
	Name        string `json:"name"`
	DisplayName string `json:"displayName"`
	JoinPolicy  string `json:"joinPolicy"`
	IsPublic    bool   `json:"isPublic"`
}

type joinRequest struct {
	Role       string `json:"role"`
	ExternalID string `json:"externalId"`
}

type inviteCodeResponse struct {
	Code      string `json:"code"`
	Role      string `json:"role"`
	ExpiresAt string `json:"expiresAt"`
}

type memberResponse struct {
	AccountID string    `json:"accountId"`
	Role      string    `json:"role"`
	JoinedAt  time.Time `json:"joinedAt"`
}

type membersPageResponse struct {
	Members []memberResponse `json:"members"`
	HasMore bool             `json:"hasMore"`
}

func toDomainResponse(d store.Domain) domainResponse {
	return domainResponse{
		ID: d.ID, Name: d.Name, DisplayName: d.DisplayName, JoinPolicy: d.JoinPolicy,
		ParentID: d.ParentID, IsPublic: d.IsPublic, MemberCount: d.MemberCount,
	}
}

func writeDomain(w http.ResponseWriter, status int, d store.Domain) {
	writeJSON(w, status, toDomainResponse(d))
}

func writeDomains(w http.ResponseWriter, domains []store.Domain) {
	responses := make([]domainResponse, len(domains))
	for i, domain := range domains {
		responses[i] = toDomainResponse(domain)
	}
	writeJSON(w, http.StatusOK, responses)
}

var uuidPattern = regexp.MustCompile(`^[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12}$`)

func isValidAccountID(id string) bool {
	return uuidPattern.MatchString(id)
}

func roleIn(memberships []authcontracts.Membership, domain string) string {
	best := ""
	for _, m := range memberships {
		if m.Domain == domain && authcontracts.RoleWeights[m.Role] > authcontracts.RoleWeights[best] {
			best = m.Role
		}
	}
	return best
}

func Mount(r chi.Router, svc *service.Service, internalSecret []byte) {
	h := &handler{svc: svc}

	r.Group(func(r chi.Router) {
		r.Use(authcontracts.RequireSignature(internalSecret))
		r.Get("/internal/memberships", h.internalMemberships)
		r.Get("/internal/members", h.internalMembers)
		r.Get("/internal/members-page", h.internalMembersPage)
		r.Post("/internal/provision", h.internalProvision)
		r.Post("/internal/domains", h.internalCreateDomain)
	})

	r.Group(func(r chi.Router) {
		r.Use(authmiddleware.RequireMeshClaims())
		r.Get("/domains", h.listPublicDomains)
		r.Post("/domains", h.createOwnDomain)
		r.Get("/me/memberships", h.myMemberships)
		r.Post("/domains/{domain}/join", h.joinDomain)
		r.Post("/domains/{domain}/invite", h.inviteMember)
		r.Delete("/domains/{domain}/members/{accountId}", h.leaveDomain)
		r.Get("/domains/{domain}/subdomains", h.listSubdomains)
		r.Post("/domains/{domain}/subdomains", h.createSubdomain)
		r.Post("/domains/{domain}/invite-codes", h.createInviteCode)
		r.Post("/invite-codes/{code}/redeem", h.redeemInviteCode)
	})
}

type handler struct {
	svc *service.Service
}

func writeErr(w http.ResponseWriter, err error) {
	switch {
	case errors.Is(err, service.ErrDomainNotFound):
		http.Error(w, err.Error(), http.StatusNotFound)
	case errors.Is(err, service.ErrInviteOnly),
		errors.Is(err, service.ErrRoleNotGrantable),
		errors.Is(err, service.ErrMemberOutranksActor):
		http.Error(w, err.Error(), http.StatusForbidden)
	case errors.Is(err, service.ErrDomainNameTaken), errors.Is(err, service.ErrLastAdminCannotLeave):
		http.Error(w, err.Error(), http.StatusConflict)
	case errors.Is(err, service.ErrInviteCodeInvalid),
		errors.Is(err, service.ErrUnknownRole),
		errors.Is(err, service.ErrUnknownJoinPolicy):
		http.Error(w, err.Error(), http.StatusBadRequest)
	default:
		log.Printf("tenancy: %v", err)
		http.Error(w, "internal error", http.StatusInternalServerError)
	}
}

// --- internal (HMAC-signed) routes ---

func (h *handler) internalMemberships(w http.ResponseWriter, r *http.Request) {
	accountID := r.URL.Query().Get("accountId")
	if !isValidAccountID(accountID) {
		http.Error(w, "accountId must be a UUID", http.StatusBadRequest)
		return
	}
	ms, err := h.svc.MembershipsFor(r.Context(), accountID)
	if err != nil {
		writeErr(w, err)
		return
	}
	writeJSON(w, http.StatusOK, ms)
}

func (h *handler) internalMembers(w http.ResponseWriter, r *http.Request) {
	accountIDs, err := h.svc.MemberIDs(r.Context(), r.URL.Query().Get("domain"))
	if err != nil {
		writeErr(w, err)
		return
	}
	writeJSON(w, http.StatusOK, accountIDs)
}

func (h *handler) internalMembersPage(w http.ResponseWriter, r *http.Request) {
	query := r.URL.Query()
	actorID, domain := query.Get("actorId"), query.Get("domain")
	offset, err := strconv.Atoi(query.Get("offset"))
	if err != nil || offset < 0 || !isValidAccountID(actorID) {
		http.Error(w, "actorId must be a UUID and offset a positive number or 0", http.StatusBadRequest)
		return
	}
	if _, ok := h.managerRole(w, r, actorID, domain); !ok {
		return
	}

	members, hasMore, err := h.svc.MembersPage(r.Context(), domain, offset)
	if err != nil {
		writeErr(w, err)
		return
	}
	page := membersPageResponse{Members: make([]memberResponse, len(members)), HasMore: hasMore}
	for i, m := range members {
		page.Members[i] = memberResponse{AccountID: m.AccountID, Role: m.Role, JoinedAt: m.JoinedAt}
	}
	writeJSON(w, http.StatusOK, page)
}

func (h *handler) internalCreateDomain(w http.ResponseWriter, r *http.Request) {
	var in service.CreateDomainInput
	if err := json.NewDecoder(r.Body).Decode(&in); err != nil {
		http.Error(w, "bad body", http.StatusBadRequest)
		return
	}
	d, err := h.svc.CreateDomain(r.Context(), in)
	if err != nil {
		writeErr(w, err)
		return
	}
	writeDomain(w, http.StatusCreated, d)
}

func (h *handler) internalProvision(w http.ResponseWriter, r *http.Request) {
	var in service.JoinInput
	if err := json.NewDecoder(r.Body).Decode(&in); err != nil {
		http.Error(w, "bad body", http.StatusBadRequest)
		return
	}
	if !isValidAccountID(in.AccountID) {
		http.Error(w, "accountId must be a UUID", http.StatusBadRequest)
		return
	}
	if err := h.svc.Join(r.Context(), in); err != nil {
		writeErr(w, err)
		return
	}
	w.WriteHeader(http.StatusNoContent)
}

// --- end-user (gateway JWT) routes ---

func (h *handler) createOwnDomain(w http.ResponseWriter, r *http.Request) {
	claims, _ := authmiddleware.FromContext(r.Context())

	var body createDomainRequest
	if err := json.NewDecoder(r.Body).Decode(&body); err != nil {
		http.Error(w, "bad body", http.StatusBadRequest)
		return
	}
	if body.Name == "" || body.DisplayName == "" {
		http.Error(w, "name and displayName are required", http.StatusBadRequest)
		return
	}

	d, err := h.svc.CreateOwnDomain(r.Context(), service.CreateOwnDomainInput{
		AccountID: claims.Sub, Name: body.Name, DisplayName: body.DisplayName,
		JoinPolicy: body.JoinPolicy, IsPublic: body.IsPublic,
	})
	if err != nil {
		writeErr(w, err)
		return
	}
	writeDomain(w, http.StatusCreated, d)
}

func (h *handler) listPublicDomains(w http.ResponseWriter, r *http.Request) {
	domains, err := h.svc.PublicDomains(r.Context())
	if err != nil {
		writeErr(w, err)
		return
	}
	writeDomains(w, domains)
}

func (h *handler) myMemberships(w http.ResponseWriter, r *http.Request) {
	claims, _ := authmiddleware.FromContext(r.Context())
	ms, err := h.svc.MembershipsFor(r.Context(), claims.Sub)
	if err != nil {
		writeErr(w, err)
		return
	}
	writeJSON(w, http.StatusOK, ms)
}

func (h *handler) joinDomain(w http.ResponseWriter, r *http.Request) {
	claims, _ := authmiddleware.FromContext(r.Context())
	var body joinRequest
	// no body means standard_customer
	if err := json.NewDecoder(r.Body).Decode(&body); err != nil && !errors.Is(err, io.EOF) {
		http.Error(w, "bad body", http.StatusBadRequest)
		return
	}

	err := h.svc.SelfJoin(r.Context(), service.JoinInput{
		AccountID: claims.Sub, DomainName: chi.URLParam(r, "domain"),
		Role: body.Role, ExternalID: body.ExternalID,
	})
	if err != nil {
		writeErr(w, err)
		return
	}
	w.WriteHeader(http.StatusNoContent)
}

// managerRole answers the request itself and returns false when the caller does not manage the domain.
// It asks the store, not the token: a token keeps its memberships for up to 15 minutes.
func (h *handler) managerRole(w http.ResponseWriter, r *http.Request, accountID, domain string) (string, bool) {
	memberships, err := h.svc.MembershipsFor(r.Context(), accountID)
	if err != nil {
		writeErr(w, err)
		return "", false
	}
	if !authpolicy.CanManageDomain(memberships, domain) {
		http.Error(w, "forbidden", http.StatusForbidden)
		return "", false
	}
	return roleIn(memberships, domain), true
}

func (h *handler) inviteMember(w http.ResponseWriter, r *http.Request) {
	claims, _ := authmiddleware.FromContext(r.Context())
	domain := chi.URLParam(r, "domain")

	actorRole, ok := h.managerRole(w, r, claims.Sub, domain)
	if !ok {
		return
	}

	var body struct{ AccountID, Role string }
	if err := json.NewDecoder(r.Body).Decode(&body); err != nil {
		http.Error(w, "bad body", http.StatusBadRequest)
		return
	}
	if !isValidAccountID(body.AccountID) {
		http.Error(w, "accountId must be a UUID", http.StatusBadRequest)
		return
	}

	err := h.svc.Invite(r.Context(), service.InviteInput{
		AccountID: body.AccountID, DomainName: domain, Role: body.Role,
		ActorRole: actorRole,
	})
	if err != nil {
		writeErr(w, err)
		return
	}
	w.WriteHeader(http.StatusNoContent)
}

func (h *handler) leaveDomain(w http.ResponseWriter, r *http.Request) {
	claims, _ := authmiddleware.FromContext(r.Context())
	domain := chi.URLParam(r, "domain")
	target := chi.URLParam(r, "accountId")

	if !isValidAccountID(target) {
		http.Error(w, "accountId must be a UUID", http.StatusBadRequest)
		return
	}

	// Anyone may remove themselves (an identity check, not a policy decision);
	// removing someone else needs domain admin.
	var err error
	if target == claims.Sub {
		err = h.svc.Leave(r.Context(), target, domain)
	} else {
		actorRole, ok := h.managerRole(w, r, claims.Sub, domain)
		if !ok {
			return
		}
		err = h.svc.Remove(r.Context(), actorRole, target, domain)
	}
	if err != nil {
		writeErr(w, err)
		return
	}
	w.WriteHeader(http.StatusNoContent)
}

func (h *handler) createSubdomain(w http.ResponseWriter, r *http.Request) {
	claims, _ := authmiddleware.FromContext(r.Context())
	parent := chi.URLParam(r, "domain")

	if _, ok := h.managerRole(w, r, claims.Sub, parent); !ok {
		return
	}

	var body createDomainRequest
	if err := json.NewDecoder(r.Body).Decode(&body); err != nil {
		http.Error(w, "bad body", http.StatusBadRequest)
		return
	}
	if body.Name == "" || body.DisplayName == "" {
		http.Error(w, "name and displayName are required", http.StatusBadRequest)
		return
	}

	d, err := h.svc.CreateSubdomain(r.Context(), service.CreateSubdomainInput{
		AccountID: claims.Sub, ParentDomainName: parent, Name: body.Name, DisplayName: body.DisplayName,
		JoinPolicy: body.JoinPolicy, IsPublic: body.IsPublic,
	})
	if err != nil {
		writeErr(w, err)
		return
	}
	writeDomain(w, http.StatusCreated, d)
}

func (h *handler) listSubdomains(w http.ResponseWriter, r *http.Request) {
	claims, _ := authmiddleware.FromContext(r.Context())
	parent := chi.URLParam(r, "domain")

	// the list has hidden subdomains too; 404 so a hidden parent stays hidden
	if roleIn(claims.Memberships, parent) == "" {
		writeErr(w, service.ErrDomainNotFound)
		return
	}

	subs, err := h.svc.ListSubdomains(r.Context(), parent)
	if err != nil {
		writeErr(w, err)
		return
	}
	writeDomains(w, subs)
}

func (h *handler) createInviteCode(w http.ResponseWriter, r *http.Request) {
	claims, _ := authmiddleware.FromContext(r.Context())
	domain := chi.URLParam(r, "domain")

	if _, ok := h.managerRole(w, r, claims.Sub, domain); !ok {
		return
	}

	var body struct{ Role string }
	if err := json.NewDecoder(r.Body).Decode(&body); err != nil {
		http.Error(w, "bad body", http.StatusBadRequest)
		return
	}

	ic, err := h.svc.CreateInviteCode(r.Context(), service.CreateInviteCodeInput{
		DomainName: domain, Role: body.Role, CreatedBy: claims.Sub,
	})
	if err != nil {
		writeErr(w, err)
		return
	}
	writeJSON(w, http.StatusCreated, inviteCodeResponse{
		Code: ic.Code, Role: ic.Role, ExpiresAt: ic.ExpiresAt.Format(time.RFC3339),
	})
}

func (h *handler) redeemInviteCode(w http.ResponseWriter, r *http.Request) {
	claims, _ := authmiddleware.FromContext(r.Context())
	code := chi.URLParam(r, "code")

	if err := h.svc.RedeemInviteCode(r.Context(), code, claims.Sub); err != nil {
		writeErr(w, err)
		return
	}
	w.WriteHeader(http.StatusNoContent)
}

func writeJSON(w http.ResponseWriter, status int, v any) {
	w.Header().Set("Content-Type", "application/json")
	w.WriteHeader(status)
	_ = json.NewEncoder(w).Encode(v)
}

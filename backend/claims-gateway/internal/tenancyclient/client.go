package tenancyclient

import (
	"bytes"
	"context"
	"encoding/json"
	"fmt"
	"io"
	"net/http"
	"net/url"
	"strconv"
	"time"

	authcontracts "github.com/NickGhignatti/ambitwin/server/auth-contracts"
	"github.com/NickGhignatti/ambitwin/server/claims-gateway/internal/service"
)

type Client struct {
	baseURL string
	secret  []byte
	http    *http.Client
}

func New(baseURL string, secret []byte) *Client {
	return &Client{baseURL: baseURL, secret: secret, http: &http.Client{Timeout: 5 * time.Second}}
}

func (c *Client) MembershipsFor(ctx context.Context, accountID string) ([]authcontracts.Membership, error) {
	var out []authcontracts.Membership
	_, err := c.get(ctx, "/internal/memberships", url.Values{"accountId": {accountID}}, &out)
	return out, err
}

func (c *Client) MembersPage(ctx context.Context, managerID, domain string, offset int) (service.MembersPage, error) {
	var page service.MembersPage
	status, err := c.get(ctx, "/internal/members-page", url.Values{
		"actorId": {managerID}, "domain": {domain}, "offset": {strconv.Itoa(offset)},
	}, &page)
	if status == http.StatusForbidden {
		return service.MembersPage{}, service.ErrNotDomainManager
	}
	return page, err
}

// get decodes a 200 answer into decoded; any other status is an error, returned with the status.
func (c *Client) get(ctx context.Context, path string, query url.Values, decoded any) (int, error) {
	req, err := http.NewRequestWithContext(ctx, http.MethodGet, c.baseURL+path+"?"+query.Encode(), nil)
	if err != nil {
		return 0, err
	}
	authcontracts.SignRequest(req, c.secret, nil)

	resp, err := c.http.Do(req)
	if err != nil {
		return 0, fmt.Errorf("tenancy unreachable: %w", err)
	}
	defer resp.Body.Close()

	if resp.StatusCode != http.StatusOK {
		return resp.StatusCode, fmt.Errorf("tenancy returned %d", resp.StatusCode)
	}
	if err := json.NewDecoder(resp.Body).Decode(decoded); err != nil {
		return resp.StatusCode, fmt.Errorf("decoding %s: %w", path, err)
	}
	return resp.StatusCode, nil
}

func (c *Client) Provision(ctx context.Context, in service.ProvisionRequest) error {
	body, err := json.Marshal(map[string]string{
		"accountId": in.AccountID, "domainName": in.DomainName, "role": in.Role, "externalId": in.ExternalID,
	})
	if err != nil {
		return err
	}

	req, err := http.NewRequestWithContext(ctx, http.MethodPost, c.baseURL+"/internal/provision", bytes.NewReader(body))
	if err != nil {
		return err
	}
	req.Header.Set("Content-Type", "application/json")
	authcontracts.SignRequest(req, c.secret, body)

	resp, err := c.http.Do(req)
	if err != nil {
		return fmt.Errorf("tenancy unreachable: %w", err)
	}
	defer resp.Body.Close()

	switch resp.StatusCode {
	case http.StatusNoContent:
		return nil
	case http.StatusForbidden:
		return service.ErrInviteOnly
	default:
		msg, _ := io.ReadAll(resp.Body)
		return fmt.Errorf("tenancy returned %d: %s", resp.StatusCode, msg)
	}
}

var _ service.TenancyClient = (*Client)(nil)

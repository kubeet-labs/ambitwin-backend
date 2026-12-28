// Package authmiddleware verifies the internal RS256 JWT minted by claims-gateway.
package authmiddleware

import (
	"context"
	"encoding/base64"
	"encoding/json"
	"errors"
	"net/http"
	"strings"

	"github.com/MicahParks/keyfunc/v3"
	"github.com/golang-jwt/jwt/v5"

	authcontracts "github.com/NickGhignatti/ambitwin/server/auth-contracts"
)

const CookieName = "authentication_token"

type contextKey struct{}

// Retrieves the claims RequireAuthentication verified and attached to the request context.
func FromContext(ctx context.Context) (authcontracts.StandardClaims, bool) {
	c, ok := ctx.Value(contextKey{}).(authcontracts.StandardClaims)
	return c, ok
}

func extractToken(r *http.Request) string {
	if header := r.Header.Get("Authorization"); strings.HasPrefix(header, "Bearer ") {
		return strings.TrimPrefix(header, "Bearer ")
	}
	if cookie, err := r.Cookie(CookieName); err == nil {
		return cookie.Value
	}
	return ""
}

// Authenticate verifies the gateway JWT the request carries: RS256 only, pinned issuer, exp required.
func Authenticate(r *http.Request, jwks keyfunc.Keyfunc, issuer string) (authcontracts.StandardClaims, error) {
	raw := extractToken(r)
	if raw == "" {
		return authcontracts.StandardClaims{}, errors.New("unauthenticated")
	}

	token, err := jwt.Parse(raw, jwks.Keyfunc,
		jwt.WithValidMethods([]string{"RS256"}), // token with a different alg
		jwt.WithIssuer(issuer),                  // token with a different signer
		jwt.WithExpirationRequired(),            // token that never expires
	)
	if err != nil || !token.Valid {
		return authcontracts.StandardClaims{}, errors.New("invalid token")
	}

	// a verified token is header.payload.signature
	claims, err := claimsFromPayload(strings.Split(raw, ".")[1])
	if err != nil {
		return authcontracts.StandardClaims{}, errors.New("invalid token claims")
	}
	return claims, nil
}

// RequireAuthentication refuses with 401 a request Authenticate refuses.
func RequireAuthentication(jwks keyfunc.Keyfunc, issuer string) func(http.Handler) http.Handler {
	return func(next http.Handler) http.Handler {
		return http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
			claims, err := Authenticate(r, jwks, issuer)
			if err != nil {
				http.Error(w, err.Error(), http.StatusUnauthorized)
				return
			}

			ctx := context.WithValue(r.Context(), contextKey{}, claims)
			next.ServeHTTP(w, r.WithContext(ctx))
		})
	}
}

const GatewayClaimsHeader = "x-gateway-claims"

// RequireMeshClaims trusts the x-gateway-claims header the edge wrote after checking the token.
func RequireMeshClaims() func(http.Handler) http.Handler {
	return func(next http.Handler) http.Handler {
		return http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
			header := r.Header.Get(GatewayClaimsHeader)
			if header == "" {
				http.Error(w, "unauthenticated", http.StatusUnauthorized)
				return
			}

			claims, err := claimsFromPayload(header)
			if err != nil {
				http.Error(w, "invalid token claims", http.StatusUnauthorized)
				return
			}

			ctx := context.WithValue(r.Context(), contextKey{}, claims)
			next.ServeHTTP(w, r.WithContext(ctx))
		})
	}
}

// claimsFromPayload decodes the unpadded base64url JWT payload both paths carry; an empty sub is refused.
func claimsFromPayload(payload string) (authcontracts.StandardClaims, error) {
	var claims authcontracts.StandardClaims
	raw, err := base64.RawURLEncoding.DecodeString(payload)
	if err == nil {
		err = json.Unmarshal(raw, &claims)
	}
	if err == nil && claims.Sub == "" {
		err = errors.New("claims: sub is required")
	}
	return claims, err
}

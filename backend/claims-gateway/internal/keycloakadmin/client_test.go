// These tests run the real client against a minimal fake Keycloak server this
// file stands up (token + admin-users endpoints), not a mocked interface.
package keycloakadmin_test

import (
	"context"
	"encoding/json"
	"errors"
	"net/http"
	"net/http/httptest"
	"slices"
	"strings"
	"testing"

	"github.com/NickGhignatti/ambitwin/server/claims-gateway/internal/keycloakadmin"
	"github.com/NickGhignatti/ambitwin/server/claims-gateway/internal/service"
)

const (
	realm        = "ambitwin"
	clientID     = "cv-gateway"
	clientSecret = "test-secret"
)

// fakeKeycloak serves the endpoints keycloakadmin.Client talks to; any handler may
// be nil. userHandler is a subtree, matching per-user routes like /users/{id}.
func fakeKeycloak(t *testing.T, tokenHandler, usersHandler, userHandler http.HandlerFunc) *httptest.Server {
	t.Helper()
	mux := http.NewServeMux()
	if tokenHandler != nil {
		mux.HandleFunc("/realms/"+realm+"/protocol/openid-connect/token", tokenHandler)
	}
	if usersHandler != nil {
		mux.HandleFunc("/admin/realms/"+realm+"/users", usersHandler)
	}
	if userHandler != nil {
		mux.HandleFunc("/admin/realms/"+realm+"/users/", userHandler)
	}
	return httptest.NewServer(mux)
}

func TestPasswordGrant_ReturnsIDTokenOnSuccess(t *testing.T) {
	srv := fakeKeycloak(t, func(w http.ResponseWriter, r *http.Request) {
		if err := r.ParseForm(); err != nil {
			t.Fatalf("parsing form: %v", err)
		}
		if r.FormValue("grant_type") != "password" || r.FormValue("username") != "mario@unibo.it" ||
			r.FormValue("client_id") != clientID || r.FormValue("client_secret") != clientSecret {
			t.Fatalf("got form %v", r.Form)
		}
		_ = json.NewEncoder(w).Encode(map[string]string{"id_token": "the-id-token"})
	}, nil, nil)
	defer srv.Close()

	c := keycloakadmin.New(srv.URL, realm, clientID, clientSecret)
	tok, err := c.PasswordGrant(context.Background(), "mario@unibo.it", "correct-password")
	if err != nil {
		t.Fatalf("unexpected error: %v", err)
	}
	if tok != "the-id-token" {
		t.Fatalf("got %q, want the-id-token", tok)
	}
}

func TestPasswordGrant_RejectsBadCredentials(t *testing.T) {
	srv := fakeKeycloak(t, func(w http.ResponseWriter, _ *http.Request) {
		w.WriteHeader(http.StatusUnauthorized)
		_ = json.NewEncoder(w).Encode(map[string]string{"error": "invalid_grant"})
	}, nil, nil)
	defer srv.Close()

	c := keycloakadmin.New(srv.URL, realm, clientID, clientSecret)
	_, err := c.PasswordGrant(context.Background(), "mario@unibo.it", "wrong-password")
	if !errors.Is(err, service.ErrInvalidCredentials) {
		t.Fatalf("got %v, want ErrInvalidCredentials", err)
	}
}

func TestPasswordGrant_KeycloakUnreachableIsNotMistakenForBadCredentials(t *testing.T) {
	c := keycloakadmin.New("http://127.0.0.1:1", realm, clientID, clientSecret)
	_, err := c.PasswordGrant(context.Background(), "mario@unibo.it", "x")
	if err == nil {
		t.Fatal("expected an error for an unreachable Keycloak")
	}
	if errors.Is(err, service.ErrInvalidCredentials) {
		t.Fatal("an unreachable Keycloak must not look like a bad-credentials rejection")
	}
}

func TestCreateUser_SucceedsAndSendsCredentials(t *testing.T) {
	var gotBody map[string]any
	srv := fakeKeycloak(t,
		func(w http.ResponseWriter, _ *http.Request) {
			_ = json.NewEncoder(w).Encode(map[string]string{"access_token": "admin-token"})
		},
		func(w http.ResponseWriter, r *http.Request) {
			if r.Header.Get("Authorization") != "Bearer admin-token" {
				t.Fatalf("got Authorization header %q, want Bearer admin-token", r.Header.Get("Authorization"))
			}
			if err := json.NewDecoder(r.Body).Decode(&gotBody); err != nil {
				t.Fatalf("decoding request body: %v", err)
			}
			w.WriteHeader(http.StatusCreated)
		},
		nil,
	)
	defer srv.Close()

	c := keycloakadmin.New(srv.URL, realm, clientID, clientSecret)
	if err := c.CreateUser(context.Background(), "new@unibo.it", "s3cret!", "Mario Rossi"); err != nil {
		t.Fatalf("unexpected error: %v", err)
	}
	if gotBody["username"] != "new@unibo.it" || gotBody["email"] != "new@unibo.it" {
		t.Fatalf("got body %+v, want username/email set to the given email (registrationEmailAsUsername)", gotBody)
	}
	if gotBody["firstName"] != "Mario Rossi" {
		t.Fatalf("got firstName %v, want the display name (Keycloak's full-name mapper reads firstName+lastName)", gotBody["firstName"])
	}
	creds, ok := gotBody["credentials"].([]any)
	if !ok || len(creds) != 1 {
		t.Fatalf("got credentials %+v, want exactly one password credential", gotBody["credentials"])
	}
}

func TestCreateUser_OmitsFirstNameWhenNameIsEmpty(t *testing.T) {
	var gotBody map[string]any
	srv := fakeKeycloak(t,
		func(w http.ResponseWriter, _ *http.Request) {
			_ = json.NewEncoder(w).Encode(map[string]string{"access_token": "admin-token"})
		},
		func(w http.ResponseWriter, r *http.Request) {
			_ = json.NewDecoder(r.Body).Decode(&gotBody)
			w.WriteHeader(http.StatusCreated)
		},
		nil,
	)
	defer srv.Close()

	c := keycloakadmin.New(srv.URL, realm, clientID, clientSecret)
	if err := c.CreateUser(context.Background(), "new@unibo.it", "s3cret!", ""); err != nil {
		t.Fatalf("unexpected error: %v", err)
	}
	if _, present := gotBody["firstName"]; present && gotBody["firstName"] != "" {
		t.Fatalf("got firstName %v, want it omitted/empty when no display name was given", gotBody["firstName"])
	}
}

func TestCreateUser_RejectsDuplicateEmail(t *testing.T) {
	srv := fakeKeycloak(t,
		func(w http.ResponseWriter, _ *http.Request) {
			_ = json.NewEncoder(w).Encode(map[string]string{"access_token": "admin-token"})
		},
		func(w http.ResponseWriter, _ *http.Request) {
			w.WriteHeader(http.StatusConflict)
		},
		nil,
	)
	defer srv.Close()

	c := keycloakadmin.New(srv.URL, realm, clientID, clientSecret)
	err := c.CreateUser(context.Background(), "taken@unibo.it", "s3cret!", "")
	if !errors.Is(err, service.ErrEmailTaken) {
		t.Fatalf("got %v, want ErrEmailTaken", err)
	}
}

func TestCreateUser_KeycloakUnavailableIsNotMistakenForEmailTaken(t *testing.T) {
	c := keycloakadmin.New("http://127.0.0.1:1", realm, clientID, clientSecret)
	err := c.CreateUser(context.Background(), "new@unibo.it", "s3cret!", "")
	if err == nil {
		t.Fatal("expected an error for an unreachable Keycloak")
	}
	if errors.Is(err, service.ErrEmailTaken) {
		t.Fatal("an unreachable Keycloak must not look like a duplicate-email rejection")
	}
}

func TestCreateUser_AdminTokenFetchFailureIsUnavailable(t *testing.T) {
	srv := fakeKeycloak(t, func(w http.ResponseWriter, _ *http.Request) {
		w.WriteHeader(http.StatusInternalServerError)
	}, nil, nil)
	defer srv.Close()

	c := keycloakadmin.New(srv.URL, realm, clientID, clientSecret)
	err := c.CreateUser(context.Background(), "new@unibo.it", "s3cret!", "")
	if err == nil || errors.Is(err, service.ErrEmailTaken) {
		t.Fatalf("got %v, want a plain unavailable error", err)
	}
}

const testUserID = "kc-user-1"

func adminTokenHandler(w http.ResponseWriter, _ *http.Request) {
	_ = json.NewEncoder(w).Encode(map[string]string{"access_token": "admin-token"})
}

func TestGetUser_ReturnsEmailNameAndPicture(t *testing.T) {
	srv := fakeKeycloak(t, adminTokenHandler, nil, func(w http.ResponseWriter, r *http.Request) {
		if r.URL.Path != "/admin/realms/"+realm+"/users/"+testUserID {
			t.Fatalf("got path %q", r.URL.Path)
		}
		_ = json.NewEncoder(w).Encode(map[string]any{
			"email": "mario@unibo.it", "firstName": "Mario Rossi",
			"attributes": map[string][]string{"picture": {"https://lh3.googleusercontent.com/a/abc"}},
		})
	})
	defer srv.Close()

	c := keycloakadmin.New(srv.URL, realm, clientID, clientSecret)
	email, name, picture, err := c.GetUser(context.Background(), testUserID)
	if err != nil {
		t.Fatalf("unexpected error: %v", err)
	}
	if email != "mario@unibo.it" || name != "Mario Rossi" || picture != "https://lh3.googleusercontent.com/a/abc" {
		t.Fatalf("got (%q, %q, %q)", email, name, picture)
	}
}

func TestGetUser_MissingPictureAttributeIsEmptyString(t *testing.T) {
	srv := fakeKeycloak(t, adminTokenHandler, nil, func(w http.ResponseWriter, _ *http.Request) {
		_ = json.NewEncoder(w).Encode(map[string]any{
			"email": "mario@unibo.it", "firstName": "Mario Rossi",
		})
	})
	defer srv.Close()

	c := keycloakadmin.New(srv.URL, realm, clientID, clientSecret)
	_, _, picture, err := c.GetUser(context.Background(), testUserID)
	if err != nil {
		t.Fatalf("unexpected error: %v", err)
	}
	if picture != "" {
		t.Fatalf("got picture %q, want empty for a password-signup account with no picture attribute", picture)
	}
}

func TestGetUser_NotFoundIs404(t *testing.T) {
	srv := fakeKeycloak(t, adminTokenHandler, nil, func(w http.ResponseWriter, _ *http.Request) {
		w.WriteHeader(http.StatusNotFound)
	})
	defer srv.Close()

	c := keycloakadmin.New(srv.URL, realm, clientID, clientSecret)
	_, _, _, err := c.GetUser(context.Background(), testUserID)
	if !errors.Is(err, service.ErrUserNotFound) {
		t.Fatalf("got %v, want ErrUserNotFound", err)
	}
}

func TestGetUser_KeycloakUnavailableIsNotMistakenForNotFound(t *testing.T) {
	c := keycloakadmin.New("http://127.0.0.1:1", realm, clientID, clientSecret)
	_, _, _, err := c.GetUser(context.Background(), testUserID)
	if err == nil || errors.Is(err, service.ErrUserNotFound) {
		t.Fatalf("got %v, want a plain unavailable error", err)
	}
}

func TestUpdateUser_SendsUsernameAndEmailTogether(t *testing.T) {
	var gotBody map[string]any
	srv := fakeKeycloak(t, adminTokenHandler, nil, func(w http.ResponseWriter, r *http.Request) {
		if r.Method != http.MethodPut {
			t.Fatalf("got method %q, want PUT", r.Method)
		}
		_ = json.NewDecoder(r.Body).Decode(&gotBody)
		w.WriteHeader(http.StatusNoContent)
	})
	defer srv.Close()

	c := keycloakadmin.New(srv.URL, realm, clientID, clientSecret)
	if err := c.UpdateUser(context.Background(), testUserID, "new@unibo.it", ""); err != nil {
		t.Fatalf("unexpected error: %v", err)
	}
	if gotBody["username"] != "new@unibo.it" || gotBody["email"] != "new@unibo.it" {
		t.Fatalf("got body %+v, want username and email both set to the new address", gotBody)
	}
	if _, present := gotBody["firstName"]; present {
		t.Fatalf("got body %+v, must not touch firstName when only email changes", gotBody)
	}
}

func TestUpdateUser_SendsFirstNameWhenNameProvided(t *testing.T) {
	var gotBody map[string]any
	srv := fakeKeycloak(t, adminTokenHandler, nil, func(w http.ResponseWriter, r *http.Request) {
		_ = json.NewDecoder(r.Body).Decode(&gotBody)
		w.WriteHeader(http.StatusNoContent)
	})
	defer srv.Close()

	c := keycloakadmin.New(srv.URL, realm, clientID, clientSecret)
	if err := c.UpdateUser(context.Background(), testUserID, "", "Mario Rossi"); err != nil {
		t.Fatalf("unexpected error: %v", err)
	}
	if gotBody["firstName"] != "Mario Rossi" {
		t.Fatalf("got body %+v", gotBody)
	}
	if _, present := gotBody["email"]; present {
		t.Fatalf("got body %+v, must not touch email when only name changes", gotBody)
	}
}

func TestUpdateUser_RejectsDuplicateEmail(t *testing.T) {
	srv := fakeKeycloak(t, adminTokenHandler, nil, func(w http.ResponseWriter, _ *http.Request) {
		w.WriteHeader(http.StatusConflict)
	})
	defer srv.Close()

	c := keycloakadmin.New(srv.URL, realm, clientID, clientSecret)
	err := c.UpdateUser(context.Background(), testUserID, "taken@unibo.it", "")
	if !errors.Is(err, service.ErrEmailTaken) {
		t.Fatalf("got %v, want ErrEmailTaken", err)
	}
}

func TestUpdateUser_NotFoundIs404(t *testing.T) {
	srv := fakeKeycloak(t, adminTokenHandler, nil, func(w http.ResponseWriter, _ *http.Request) {
		w.WriteHeader(http.StatusNotFound)
	})
	defer srv.Close()

	c := keycloakadmin.New(srv.URL, realm, clientID, clientSecret)
	err := c.UpdateUser(context.Background(), testUserID, "new@unibo.it", "")
	if !errors.Is(err, service.ErrUserNotFound) {
		t.Fatalf("got %v, want ErrUserNotFound", err)
	}
}

func TestUpdateUser_KeycloakUnavailableIsNotMistakenForEmailTakenOrNotFound(t *testing.T) {
	c := keycloakadmin.New("http://127.0.0.1:1", realm, clientID, clientSecret)
	err := c.UpdateUser(context.Background(), testUserID, "new@unibo.it", "")
	if err == nil || errors.Is(err, service.ErrEmailTaken) || errors.Is(err, service.ErrUserNotFound) {
		t.Fatalf("got %v, want a plain unavailable error", err)
	}
}

func TestResetPassword_SendsNewPasswordCredential(t *testing.T) {
	var gotBody map[string]any
	srv := fakeKeycloak(t, adminTokenHandler, nil, func(w http.ResponseWriter, r *http.Request) {
		if r.URL.Path != "/admin/realms/"+realm+"/users/"+testUserID+"/reset-password" {
			t.Fatalf("got path %q", r.URL.Path)
		}
		_ = json.NewDecoder(r.Body).Decode(&gotBody)
		w.WriteHeader(http.StatusNoContent)
	})
	defer srv.Close()

	c := keycloakadmin.New(srv.URL, realm, clientID, clientSecret)
	if err := c.ResetPassword(context.Background(), testUserID, "new-s3cret!"); err != nil {
		t.Fatalf("unexpected error: %v", err)
	}
	if gotBody["type"] != "password" || gotBody["value"] != "new-s3cret!" || gotBody["temporary"] != false {
		t.Fatalf("got body %+v", gotBody)
	}
}

func TestResetPassword_NotFoundIs404(t *testing.T) {
	srv := fakeKeycloak(t, adminTokenHandler, nil, func(w http.ResponseWriter, _ *http.Request) {
		w.WriteHeader(http.StatusNotFound)
	})
	defer srv.Close()

	c := keycloakadmin.New(srv.URL, realm, clientID, clientSecret)
	err := c.ResetPassword(context.Background(), testUserID, "new-s3cret!")
	if !errors.Is(err, service.ErrUserNotFound) {
		t.Fatalf("got %v, want ErrUserNotFound", err)
	}
}

func TestResetPassword_KeycloakUnavailableIsNotMistakenForNotFound(t *testing.T) {
	c := keycloakadmin.New("http://127.0.0.1:1", realm, clientID, clientSecret)
	err := c.ResetPassword(context.Background(), testUserID, "new-s3cret!")
	if err == nil || errors.Is(err, service.ErrUserNotFound) {
		t.Fatalf("got %v, want a plain unavailable error", err)
	}
}

// keycloakWithSessions fakes one account; closed collects the ids of the sessions ended on it.
func keycloakWithSessions(t *testing.T, enabled bool, open ...string) (srv *httptest.Server, closed *[]string) {
	t.Helper()
	closed = &[]string{}
	mux := http.NewServeMux()
	mux.HandleFunc("/realms/"+realm+"/protocol/openid-connect/token", adminTokenHandler)
	mux.HandleFunc("GET /admin/realms/"+realm+"/users/"+testUserID, func(w http.ResponseWriter, _ *http.Request) {
		_ = json.NewEncoder(w).Encode(map[string]bool{"enabled": enabled})
	})
	mux.HandleFunc("GET /admin/realms/"+realm+"/users/"+testUserID+"/sessions", func(w http.ResponseWriter, _ *http.Request) {
		sessions := []map[string]string{}
		for _, id := range open {
			sessions = append(sessions, map[string]string{"id": id})
		}
		_ = json.NewEncoder(w).Encode(sessions)
	})
	mux.HandleFunc("DELETE /admin/realms/"+realm+"/sessions/{id}", func(w http.ResponseWriter, r *http.Request) {
		if !slices.Contains(open, r.PathValue("id")) {
			w.WriteHeader(http.StatusNotFound)
			return
		}
		*closed = append(*closed, r.PathValue("id"))
		w.WriteHeader(http.StatusNoContent)
	})
	srv = httptest.NewServer(mux)
	t.Cleanup(srv.Close)
	return srv, closed
}

func TestSessionOpen(t *testing.T) {
	for name, tc := range map[string]struct {
		enabled         bool
		userID, session string
		want            bool
	}{
		"still open":       {true, testUserID, "phone", true},
		"ended":            {true, testUserID, "stolen", false},
		"account disabled": {false, testUserID, "phone", false},
		"account deleted":  {true, "gone", "phone", false},
	} {
		t.Run(name, func(t *testing.T) {
			srv, _ := keycloakWithSessions(t, tc.enabled, "laptop", "phone")
			got, err := keycloakadmin.New(srv.URL, realm, clientID, clientSecret).SessionOpen(context.Background(), tc.userID, tc.session)
			if err != nil || got != tc.want {
				t.Fatalf("got (%v, %v), want %v", got, err, tc.want)
			}
		})
	}
}

func TestEndSession_AlreadyEndedIsNotAnError(t *testing.T) {
	srv, closed := keycloakWithSessions(t, true, "laptop")
	c := keycloakadmin.New(srv.URL, realm, clientID, clientSecret)
	for _, id := range []string{"laptop", "long-gone"} {
		if err := c.EndSession(context.Background(), id); err != nil {
			t.Fatalf("ending %q: %v", id, err)
		}
	}
	if !slices.Equal(*closed, []string{"laptop"}) {
		t.Fatalf("closed %v, want only laptop", *closed)
	}
}

func TestEndOtherSessions_KeepsTheCallersOwn(t *testing.T) {
	srv, closed := keycloakWithSessions(t, true, "laptop", "phone", "stolen")
	c := keycloakadmin.New(srv.URL, realm, clientID, clientSecret)
	if err := c.EndOtherSessions(context.Background(), testUserID, "phone"); err != nil {
		t.Fatalf("unexpected error: %v", err)
	}
	if !slices.Equal(*closed, []string{"laptop", "stolen"}) {
		t.Fatalf("closed %v, want everything but phone", *closed)
	}
}

func TestPasswordPolicyRefusalIsAWeakPassword(t *testing.T) {
	for body, wantWeak := range map[string]bool{
		`{"error":"invalidPasswordMinLengthMessage","error_description":"Invalid password: minimum length 15."}`: true,
		`{"errorMessage":"error-invalid-email"}`: false,
	} {
		refuse := func(w http.ResponseWriter, _ *http.Request) {
			w.WriteHeader(http.StatusBadRequest)
			_, _ = w.Write([]byte(body))
		}
		srv := fakeKeycloak(t, adminTokenHandler, refuse, refuse)
		defer srv.Close()

		c := keycloakadmin.New(srv.URL, realm, clientID, clientSecret)
		for name, err := range map[string]error{
			"CreateUser":    c.CreateUser(context.Background(), "new@unibo.it", "short", ""),
			"ResetPassword": c.ResetPassword(context.Background(), testUserID, "short"),
		} {
			if err == nil || errors.Is(err, service.ErrWeakPassword) != wantWeak {
				t.Errorf("%s on %s: got %v, want weak password = %v", name, body, err, wantWeak)
			}
		}
	}
}

// --- transport and unexpected-status sweeps ---
//
// Every method here follows the same shape: fetch an admin token, call the admin
// API, then map the status. The happy paths and the meaningful statuses (409, 404,
// 401) are covered above; these two sweeps cover what is left — the transport
// failing outright, and Keycloak answering something nobody anticipated. Both must
// be errors: returning nil would report a user created, updated or reset when
// nothing happened.

func callEachMethod(c *keycloakadmin.Client) map[string]func() error {
	ctx := context.Background()
	return map[string]func() error{
		"PasswordGrant": func() error { _, err := c.PasswordGrant(ctx, "mario@unibo.it", "pw"); return err },
		"CreateUser":    func() error { return c.CreateUser(ctx, "mario@unibo.it", "pw", "Mario") },
		"GetUser":       func() error { _, _, _, err := c.GetUser(ctx, testUserID); return err },
		"UpdateUser":    func() error { return c.UpdateUser(ctx, testUserID, "mario@unibo.it", "Mario") },
		"ResetPassword": func() error { return c.ResetPassword(ctx, testUserID, "new-pw") },
		"SessionOpen":   func() error { _, err := c.SessionOpen(ctx, testUserID, "sid-1"); return err },
		"EndSession":    func() error { return c.EndSession(ctx, "sid-1") },
	}
}

func TestEveryMethod_UnreachableKeycloakIsAnError(t *testing.T) {
	c := keycloakadmin.New("http://127.0.0.1:1", realm, clientID, clientSecret)
	for name, call := range callEachMethod(c) {
		t.Run(name, func(t *testing.T) {
			if err := call(); err == nil {
				t.Fatal("got nil against a closed port, want an error")
			}
		})
	}
}

func TestEveryMethod_UnparseableBaseURLIsAnError(t *testing.T) {
	c := keycloakadmin.New("http://\x7f-control-char", realm, clientID, clientSecret)
	for name, call := range callEachMethod(c) {
		t.Run(name, func(t *testing.T) {
			if err := call(); err == nil {
				t.Fatal("got nil for a base URL that cannot form a request, want an error")
			}
		})
	}
}

// 418 stands in for "a status this code has no branch for". It must fall to the
// default arm and name the status, not be mistaken for success.
func TestEveryMethod_UnexpectedStatusIsAnErrorNamingIt(t *testing.T) {
	teapot := func(w http.ResponseWriter, _ *http.Request) { w.WriteHeader(http.StatusTeapot) }

	t.Run("token endpoint", func(t *testing.T) {
		srv := fakeKeycloak(t, teapot, nil, nil)
		defer srv.Close()
		_, err := keycloakadmin.New(srv.URL, realm, clientID, clientSecret).PasswordGrant(context.Background(), "mario@unibo.it", "pw")
		if err == nil || !strings.Contains(err.Error(), "418") {
			t.Fatalf("got %v, want an error naming status 418", err)
		}
	})

	for name, mk := range map[string]func(*httptest.Server) error{
		"CreateUser": func(s *httptest.Server) error {
			return keycloakadmin.New(s.URL, realm, clientID, clientSecret).CreateUser(context.Background(), "m@u.it", "pw", "Mario")
		},
		"GetUser": func(s *httptest.Server) error {
			_, _, _, err := keycloakadmin.New(s.URL, realm, clientID, clientSecret).GetUser(context.Background(), testUserID)
			return err
		},
		"UpdateUser": func(s *httptest.Server) error {
			return keycloakadmin.New(s.URL, realm, clientID, clientSecret).UpdateUser(context.Background(), testUserID, "m@u.it", "Mario")
		},
		"ResetPassword": func(s *httptest.Server) error {
			return keycloakadmin.New(s.URL, realm, clientID, clientSecret).ResetPassword(context.Background(), testUserID, "new-pw")
		},
		"SessionOpen": func(s *httptest.Server) error {
			_, err := keycloakadmin.New(s.URL, realm, clientID, clientSecret).SessionOpen(context.Background(), testUserID, "sid-1")
			return err
		},
	} {
		t.Run(name, func(t *testing.T) {
			srv := fakeKeycloak(t, adminTokenHandler, teapot, teapot)
			defer srv.Close()
			err := mk(srv)
			if err == nil || !strings.Contains(err.Error(), "418") {
				t.Fatalf("got %v, want an error naming status 418", err)
			}
		})
	}
}

// A 200 whose body is not the expected JSON is a broken peer, not an empty result.
func TestUndecodableResponsesAreErrors(t *testing.T) {
	garbage := func(w http.ResponseWriter, _ *http.Request) { _, _ = w.Write([]byte("not json")) }

	t.Run("token endpoint", func(t *testing.T) {
		srv := fakeKeycloak(t, garbage, nil, nil)
		defer srv.Close()
		_, err := keycloakadmin.New(srv.URL, realm, clientID, clientSecret).PasswordGrant(context.Background(), "mario@unibo.it", "pw")
		if err == nil || !strings.Contains(err.Error(), "decod") {
			t.Fatalf("got %v, want a decode error", err)
		}
	})

	t.Run("admin token used by GetUser", func(t *testing.T) {
		srv := fakeKeycloak(t, garbage, nil, nil)
		defer srv.Close()
		_, _, _, err := keycloakadmin.New(srv.URL, realm, clientID, clientSecret).GetUser(context.Background(), testUserID)
		if err == nil {
			t.Fatal("got nil, want the admin-token decode failure to propagate")
		}
	})

	t.Run("user representation", func(t *testing.T) {
		srv := fakeKeycloak(t, adminTokenHandler, nil, garbage)
		defer srv.Close()
		_, _, _, err := keycloakadmin.New(srv.URL, realm, clientID, clientSecret).GetUser(context.Background(), testUserID)
		if err == nil || !strings.Contains(err.Error(), "decod") {
			t.Fatalf("got %v, want a decode error", err)
		}
	})
}

func TestPeople_AsksForEveryIDInOneCall(t *testing.T) {
	srv := fakeKeycloak(t, adminTokenHandler, func(w http.ResponseWriter, r *http.Request) {
		if search := r.URL.Query().Get("search"); search != "id:id-1 id-2 id-3" {
			t.Errorf("got search %q", search)
		}
		// Google accounts have both names; a sign-up keeps the whole name in firstName
		_, _ = w.Write([]byte(`[{"id":"id-1","email":"ada@acme.io","firstName":"Ada","lastName":"Lovelace"},
			{"id":"id-2","email":"mario@unibo.it","firstName":"Mario Rossi"}]`))
	}, nil)
	defer srv.Close()

	people, err := keycloakadmin.New(srv.URL, realm, clientID, clientSecret).People(context.Background(), []string{"id-1", "id-2", "id-3"})
	if err != nil {
		t.Fatalf("unexpected error: %v", err)
	}
	if len(people) != 2 || people["id-1"] != (service.Person{Name: "Ada Lovelace", Email: "ada@acme.io"}) ||
		people["id-2"] != (service.Person{Name: "Mario Rossi", Email: "mario@unibo.it"}) {
		t.Fatalf("got %+v", people)
	}
}

func TestPeople_ARefusalIsAnErrorNotAnEmptyList(t *testing.T) {
	srv := fakeKeycloak(t, adminTokenHandler, func(w http.ResponseWriter, _ *http.Request) {
		w.WriteHeader(http.StatusForbidden)
	}, nil)
	defer srv.Close()

	if _, err := keycloakadmin.New(srv.URL, realm, clientID, clientSecret).People(context.Background(), []string{"id-1"}); err == nil {
		t.Fatal("got no error, want one")
	}
}

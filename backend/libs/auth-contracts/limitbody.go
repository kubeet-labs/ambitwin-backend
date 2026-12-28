package authcontracts

import (
	"net/http"
	"time"
)

// maxBodyBytes fits every JSON body the Go services accept.
const maxBodyBytes = 64 << 10

// LimitBody gives each request at most 64 KiB of body and 30 s to send it.
func LimitBody(next http.Handler) http.Handler {
	return http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		// not http.Server.ReadTimeout: it also closes idle connections while the proxy reuses them
		_ = http.NewResponseController(w).SetReadDeadline(time.Now().Add(30 * time.Second))
		r.Body = http.MaxBytesReader(w, r.Body, maxBodyBytes)
		next.ServeHTTP(w, r)
	})
}

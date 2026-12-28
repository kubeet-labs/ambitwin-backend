package authcontracts

import (
	"io"
	"net/http"
	"net/http/httptest"
	"strings"
	"testing"
	"time"
)

type deadlineRecorder struct {
	*httptest.ResponseRecorder
	readDeadline time.Time
}

func (d *deadlineRecorder) SetReadDeadline(deadline time.Time) error {
	d.readDeadline = deadline
	return nil
}

func TestLimitBody_ReadsUpTo64KiBWithin30Seconds(t *testing.T) {
	handler := LimitBody(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		if _, err := io.ReadAll(r.Body); err != nil {
			w.WriteHeader(http.StatusBadRequest)
		}
	}))

	for size, want := range map[int]int{64 << 10: http.StatusOK, 64<<10 + 1: http.StatusBadRequest} {
		rec := &deadlineRecorder{ResponseRecorder: httptest.NewRecorder()}
		handler.ServeHTTP(rec, httptest.NewRequest(http.MethodPost, "/", strings.NewReader(strings.Repeat("x", size))))
		if rec.Code != want {
			t.Errorf("%d bytes: got %d, want %d", size, rec.Code, want)
		}
		if left := time.Until(rec.readDeadline); left <= 0 || left > 30*time.Second {
			t.Errorf("%d bytes: %s left to send the body, want at most 30s", size, left)
		}
	}
}

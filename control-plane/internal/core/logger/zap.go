package logger

import (
	"net/http"
	"time"

	"github.com/go-chi/chi/v5/middleware"
	"go.uber.org/zap"
)

func Init(env string) *zap.Logger {
	var logger *zap.Logger
	var err error

	if env == "production" {
		logger, err = zap.NewProduction()
	} else {
		logger, err = zap.NewDevelopment()
	}

	if err != nil {
		panic("Failed to initialize zap logger: " + err.Error())
	}

	return logger
}

// Middleware injects X-Request-ID from Chi into structured logs
func Middleware(l *zap.Logger) func(next http.Handler) http.Handler {
	return func(next http.Handler) http.Handler {
		return http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
			start := time.Now()
			reqID := middleware.GetReqID(r.Context())
			
			// Custom structured properties
			logAttrs := []zap.Field{
				zap.String("req_id", reqID), // Crucial for Correlation ID across boundary
				zap.String("method", r.Method),
				zap.String("path", r.URL.Path),
			}

			// Capture status wrapper
			ww := middleware.NewWrapResponseWriter(w, r.ProtoMajor)

			defer func() {
				logAttrs = append(logAttrs,
					zap.Int("status", ww.Status()),
					zap.Int("bytes", ww.BytesWritten()),
					zap.Duration("latency", time.Since(start)),
				)
				l.Info("Handled HTTP Request", logAttrs...)
			}()

			next.ServeHTTP(ww, r)
		})
	}
}

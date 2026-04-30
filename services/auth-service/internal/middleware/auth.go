package middleware

import (
	"context"
	"net/http"
	"strings"

	"github.com/bellwether-swe/auth-service/pkg/jwt"
)

type contextKey string

const userContextKey contextKey = "user"

func AuthMiddleware(next http.Handler) http.Handler {
	return http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		// Skip auth for public routes
		if isPublicRoute(r.URL.Path) {
			next.ServeHTTP(w, r)
			return
		}

		// Extract token from Authorization header
		authHeader := r.Header.Get("Authorization")
		if authHeader == "" {
			http.Error(w, "Missing authorization header", http.StatusUnauthorized)
			return
		}

		// Check Bearer token format
		tokenParts := strings.Split(authHeader, " ")
		if len(tokenParts) != 2 || tokenParts[0] != "Bearer" {
			http.Error(w, "Invalid authorization header format", http.StatusUnauthorized)
			return
		}

		tokenString := tokenParts[1]

		// TODO: Validate JWT token
		claims, err := jwt.ValidateToken(tokenString)
		if err != nil {
			http.Error(w, "Invalid token", http.StatusUnauthorized)
			return
		}

		// TODO: Add user to context
		ctx := context.WithValue(r.Context(), userContextKey, claims)
		next.ServeHTTP(w, r.WithContext(ctx))
	})
}

func isPublicRoute(path string) bool {
	publicRoutes := []string{
		"/api/v1/auth/register",
		"/api/v1/auth/login",
	}

	for _, route := range publicRoutes {
		if path == route {
			return true
		}
	}
	return false
}

// GetUserFromContext extracts user claims from request context
func GetUserFromContext(ctx context.Context) (*jwt.Claims, bool) {
	user, ok := ctx.Value(userContextKey).(*jwt.Claims)
	return user, ok
}
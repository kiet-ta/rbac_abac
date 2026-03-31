package httpx

import (
	"encoding/json"
	"io"
	"net/http"
	"strings"
)

type DecodeError struct {
	Status  int
	Code    string
	Message string
}

func DecodeJSONBody(w http.ResponseWriter, r *http.Request, dst any, maxBytes int64) *DecodeError {
	if !strings.HasPrefix(r.Header.Get("Content-Type"), "application/json") {
		return &DecodeError{
			Status:  http.StatusUnsupportedMediaType,
			Code:    "unsupported_media_type",
			Message: "Content-Type must be application/json",
		}
	}

	r.Body = http.MaxBytesReader(w, r.Body, maxBytes)

	decoder := json.NewDecoder(r.Body)
	decoder.DisallowUnknownFields()

	if err := decoder.Decode(dst); err != nil {
		return &DecodeError{Status: http.StatusBadRequest, Code: "invalid_json", Message: "Request body must be valid JSON"}
	}

	if err := decoder.Decode(&struct{}{}); err != io.EOF {
		return &DecodeError{
			Status:  http.StatusBadRequest,
			Code:    "invalid_json_shape",
			Message: "JSON body must contain a single object",
		}
	}

	return nil
}

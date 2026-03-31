.PHONY: run build test lint clean proto

run:
	go run cmd/server/main.go

build:
	go build -o bin/server cmd/server/main.go

test:
	go test -v ./...

lint:
	golangci-lint run

migrate-create:
	migrate create -ext sql -dir internal/migrations -seq $(name)

migrate-up:
	migrate -path internal/migrations -database "$(DATABASE_URL)" up

migrate-down:
	migrate -path internal/migrations -database "$(DATABASE_URL)" down

proto:
	protoc --go_out=. --go-grpc_out=. ../contracts/authz_ast.proto

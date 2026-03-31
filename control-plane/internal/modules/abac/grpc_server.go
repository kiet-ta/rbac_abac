package abac

import (
	"context"

	authzpb "github.com/authz-engine/control-plane/contracts/authz"
	"google.golang.org/grpc"
	"google.golang.org/protobuf/encoding/protojson"
)

// GrpcServer implements the ControlPlaneInternalService from the Protobuf contract.
type GrpcServer struct {
	authzpb.UnimplementedControlPlaneInternalServiceServer
	svc Service
}

func NewGrpcServer(svc Service) *GrpcServer {
	return &GrpcServer{svc: svc}
}

func (s *GrpcServer) Register(server *grpc.Server) {
	authzpb.RegisterControlPlaneInternalServiceServer(server, s)
}

func (s *GrpcServer) GetPolicies(ctx context.Context, req *authzpb.GetPoliciesRequest) (*authzpb.GetPoliciesResponse, error) {
	policy, err := s.svc.GetPolicy(ctx, req.PolicyId)
	if err != nil {
		// Log error, but return Not Found to the gRPC client
		return &authzpb.GetPoliciesResponse{Found: false}, nil
	}

	// Unmarshal the JSONB string from Postgres directly into the Protobuf ASTNode message
	astNode := &authzpb.ASTNode{}
	if err := protojson.Unmarshal([]byte(policy.ConditionAST), astNode); err != nil {
		return nil, err
	}

	return &authzpb.GetPoliciesResponse{
		Found: true,
		Ast:   astNode,
	}, nil
}

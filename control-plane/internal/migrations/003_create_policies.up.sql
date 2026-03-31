CREATE TABLE policies (
    id UUID PRIMARY KEY,
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    resource VARCHAR(255) NOT NULL,
    action VARCHAR(255) NOT NULL,
    condition_ast JSONB NOT NULL,
    priority INT NOT NULL DEFAULT 0
);

CREATE INDEX idx_policies_tenant_id ON policies(tenant_id);

-- GIN Index on the JSONB AST for rapid filtering and lookups
CREATE INDEX idx_policies_condition_ast_gin ON policies USING GIN (condition_ast);

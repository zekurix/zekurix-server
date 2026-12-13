-- Create permissions table
CREATE TABLE permissions (
    name TEXT PRIMARY KEY CHECK (length(name) > 0)
);

-- Insert the permissions
INSERT INTO permissions (name) VALUES
    ('roles:create'),
    ('roles:read'),
    ('roles:update'),
    ('roles:anyone:update'),
    ('roles:delete'),
    ('roles:assign'),
    ('roles:unassign'),
    ('users:create'),
    ('users:read'),
    ('users:delete'),
    ('groups:create'),
    ('groups:read'),
    ('groups:delete');

-- Create roles table
CREATE TABLE roles (
    id UUID PRIMARY KEY,
    name VARCHAR(255) NOT NULL UNIQUE CHECK (length(name) > 0),
    builtin BOOLEAN NOT NULL DEFAULT FALSE
);

-- Create roles - permissions association table
CREATE TABLE role_permissions (
    role_id UUID NOT NULL REFERENCES roles(id) ON DELETE CASCADE,
    permission TEXT NOT NULL REFERENCES permissions(name) ON DELETE RESTRICT,
    PRIMARY KEY (role_id, permission)
);

-- Create users - roles association table
CREATE TABLE user_roles (
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    role_id UUID NOT NULL REFERENCES roles(id) ON DELETE CASCADE,
    PRIMARY KEY (user_id, role_id));

-- Create super-admin role
INSERT INTO roles (id, name, builtin)
VALUES (
    uuidv7(),
    'super-admin',
    TRUE
);

-- Grant all permissions to super-admin
INSERT INTO role_permissions (role_id, permission)
SELECT
    r.id,
    p.name
FROM roles AS r
CROSS JOIN permissions AS p
WHERE r.name = 'super-admin';

-- Create anyone role
INSERT INTO roles (id, name, builtin)
VALUES (
    uuidv7(),
    'anyone',
    TRUE
);

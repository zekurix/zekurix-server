-- Create groups table
CREATE TABLE groups (
    id UUID PRIMARY KEY
);

-- Create groups - members association table
CREATE TABLE group_members (
    group_id UUID NOT NULL REFERENCES groups(id) ON DELETE CASCADE,
    member_user_id UUID REFERENCES users(id) ON DELETE CASCADE,
    member_group_id UUID REFERENCES groups(id) ON DELETE CASCADE,

    CONSTRAINT exactly_one_member CHECK (
        (member_user_id IS NOT NULL) <> (member_group_id IS NOT NULL)
    ),

    CONSTRAINT no_self_membership CHECK (
        group_id <> member_group_id
    ),

    UNIQUE (group_id, member_user_id),
    UNIQUE (group_id, member_group_id)
);

-- Indexes for member lookups and cascading deletes
CREATE INDEX group_members_member_user_id_idx
    ON group_members(member_user_id)
    WHERE member_user_id IS NOT NULL;

CREATE INDEX group_members_member_group_id_idx
    ON group_members(member_group_id)
    WHERE member_group_id IS NOT NULL;

-- Prevent cycles in nested group memberships
CREATE FUNCTION prevent_group_membership_cycles()
RETURNS TRIGGER
LANGUAGE plpgsql
VOLATILE
AS $$
BEGIN
    -- User memberships cannot create cycles
    IF NEW.member_group_id IS NULL THEN
        RETURN NEW;
    END IF;

    -- Skip unchanged group memberships
    IF TG_OP = 'UPDATE' THEN
        IF NEW.group_id = OLD.group_id AND NEW.member_group_id = OLD.member_group_id THEN
            RETURN NEW;
        END IF;
    END IF;

    -- The concurrency guarantee relies on READ COMMITTED
    IF current_setting('transaction_isolation') <> 'read committed' THEN
        RAISE EXCEPTION
            'Group membership modifications require READ COMMITTED isolation'
            USING ERRCODE = '25000';
    END IF;

    -- Serialize modifications to the group hierarchy
    PERFORM pg_advisory_xact_lock(
        hashtextextended('zekurix:group_members:hierarchy', 0)
    );

    -- Reject memberships that would introduce a cycle
    IF EXISTS (
        WITH RECURSIVE descendants(id) AS (
            SELECT NEW.member_group_id
            UNION
            SELECT gm.member_group_id
            FROM group_members gm
            JOIN descendants d ON gm.group_id = d.id
            WHERE gm.member_group_id IS NOT NULL
        )
        SELECT 1
        FROM descendants
        WHERE id = NEW.group_id
    ) THEN
        RAISE EXCEPTION
            'Group membership cycle detected'
            USING
                ERRCODE = '23514',
                CONSTRAINT = 'no_group_membership_cycles';
    END IF;

    RETURN NEW;
END;
$$;

-- Enforce acyclic group memberships
CREATE TRIGGER check_group_membership_cycles
BEFORE INSERT OR UPDATE OF group_id, member_group_id
ON group_members
FOR EACH ROW
EXECUTE FUNCTION prevent_group_membership_cycles();

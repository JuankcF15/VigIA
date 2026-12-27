-- Population registration and per-member import lifecycle.
-- A population may be registered before its process data is imported.

ALTER TABLE evaluation_populations
    ADD COLUMN IF NOT EXISTS manifest_hash TEXT,
    ADD COLUMN IF NOT EXISTS metadata JSONB NOT NULL DEFAULT '{}'::jsonb;

ALTER TABLE population_members
    DROP CONSTRAINT IF EXISTS population_members_source_process_id_fkey,
    ADD COLUMN IF NOT EXISTS import_status TEXT NOT NULL DEFAULT 'pending',
    ADD COLUMN IF NOT EXISTS updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW();

CREATE INDEX IF NOT EXISTS population_members_import_status_idx
    ON population_members (population_id, import_status);

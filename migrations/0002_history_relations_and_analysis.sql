-- Persistencia versionada, relaciones verificadas y análisis reproducible.
-- La migración conserva las tablas de 0001 como proyecciones actuales.

ALTER TABLE import_runs
    ADD COLUMN IF NOT EXISTS command TEXT,
    ADD COLUMN IF NOT EXISTS options JSONB NOT NULL DEFAULT '{}'::jsonb,
    ADD COLUMN IF NOT EXISTS code_version TEXT,
    ADD COLUMN IF NOT EXISTS configuration_hash TEXT,
    ADD COLUMN IF NOT EXISTS data_snapshot_hash TEXT;

CREATE TABLE IF NOT EXISTS data_sources (
    source TEXT NOT NULL,
    dataset_id TEXT NOT NULL,
    display_name TEXT,
    source_url TEXT,
    temporal_coverage_start TEXT,
    temporal_coverage_end TEXT,
    retrieval_method TEXT,
    schema_hash TEXT,
    quality_status TEXT NOT NULL DEFAULT 'unknown',
    enabled_indicators JSONB NOT NULL DEFAULT '[]'::jsonb,
    metadata JSONB NOT NULL DEFAULT '{}'::jsonb,
    last_observed_at TIMESTAMPTZ,
    PRIMARY KEY (source, dataset_id)
);

CREATE TABLE IF NOT EXISTS normalized_record_versions (
    id BIGSERIAL PRIMARY KEY,
    source TEXT NOT NULL,
    entity_type TEXT NOT NULL,
    entity_key TEXT NOT NULL,
    process_id TEXT,
    contract_id TEXT,
    import_run_id BIGINT NOT NULL REFERENCES import_runs(id),
    raw_record_id BIGINT NOT NULL REFERENCES raw_records(id),
    content_hash TEXT NOT NULL,
    payload JSONB NOT NULL,
    observed_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (import_run_id, source, entity_type, entity_key, content_hash)
);

CREATE INDEX IF NOT EXISTS normalized_record_versions_entity_idx
    ON normalized_record_versions (source, entity_type, entity_key, observed_at DESC);

CREATE INDEX IF NOT EXISTS normalized_record_versions_process_idx
    ON normalized_record_versions (source, process_id, observed_at DESC);

CREATE INDEX IF NOT EXISTS normalized_record_versions_contract_idx
    ON normalized_record_versions (source, contract_id, observed_at DESC);

CREATE TABLE IF NOT EXISTS process_versions (
    id BIGSERIAL PRIMARY KEY,
    source TEXT NOT NULL,
    process_id TEXT NOT NULL,
    portfolio_id TEXT,
    ocid TEXT,
    import_run_id BIGINT NOT NULL REFERENCES import_runs(id),
    raw_record_id BIGINT REFERENCES raw_records(id),
    content_hash TEXT NOT NULL,
    normalized_payload JSONB NOT NULL,
    publication_date TEXT,
    modality_raw TEXT,
    modality_normalized TEXT,
    status TEXT,
    observed_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (source, process_id, content_hash, import_run_id)
);

CREATE INDEX IF NOT EXISTS process_versions_lookup_idx
    ON process_versions (source, process_id, observed_at DESC);

CREATE TABLE IF NOT EXISTS document_versions (
    id BIGSERIAL PRIMARY KEY,
    source TEXT NOT NULL,
    document_id TEXT NOT NULL,
    import_run_id BIGINT NOT NULL REFERENCES import_runs(id),
    process_id TEXT,
    contract_id TEXT,
    content_hash TEXT NOT NULL,
    source_url TEXT,
    local_uri TEXT,
    mime_type TEXT,
    sha256 TEXT,
    extraction_status TEXT,
    metadata JSONB NOT NULL DEFAULT '{}'::jsonb,
    fetched_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (source, document_id, content_hash, import_run_id)
);

CREATE INDEX IF NOT EXISTS document_versions_lookup_idx
    ON document_versions (source, document_id, fetched_at DESC);

CREATE TABLE IF NOT EXISTS ocds_release_versions (
    id BIGSERIAL PRIMARY KEY,
    source TEXT NOT NULL,
    ocid TEXT NOT NULL,
    release_id TEXT NOT NULL,
    import_run_id BIGINT NOT NULL REFERENCES import_runs(id),
    source_hash TEXT NOT NULL,
    payload JSONB NOT NULL,
    published_date TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (source, release_id, source_hash, import_run_id)
);

CREATE INDEX IF NOT EXISTS ocds_release_versions_lookup_idx
    ON ocds_release_versions (source, ocid, release_id, created_at DESC);

ALTER TABLE quality_reports
    ADD COLUMN IF NOT EXISTS scanned_rows BIGINT,
    ADD COLUMN IF NOT EXISTS accepted_rows BIGINT,
    ADD COLUMN IF NOT EXISTS flagged_rows BIGINT,
    ADD COLUMN IF NOT EXISTS rejected_rows BIGINT,
    ADD COLUMN IF NOT EXISTS quarantined_rows BIGINT,
    ADD COLUMN IF NOT EXISTS engine_version TEXT;

ALTER TABLE quality_records
    ADD COLUMN IF NOT EXISTS raw_record_id BIGINT REFERENCES raw_records(id),
    ADD COLUMN IF NOT EXISTS entity_type TEXT,
    ADD COLUMN IF NOT EXISTS entity_key TEXT,
    ADD COLUMN IF NOT EXISTS issue_codes JSONB NOT NULL DEFAULT '[]'::jsonb;

CREATE INDEX IF NOT EXISTS quality_records_lookup_idx
    ON quality_records (import_run_id, dataset_id, disposition);

ALTER TABLE import_rejections
    ADD COLUMN IF NOT EXISTS raw_record_id BIGINT REFERENCES raw_records(id),
    ADD COLUMN IF NOT EXISTS stage TEXT,
    ADD COLUMN IF NOT EXISTS issue_code TEXT;

CREATE TABLE IF NOT EXISTS entity_links (
    id BIGSERIAL PRIMARY KEY,
    source TEXT NOT NULL,
    from_entity_type TEXT NOT NULL,
    from_entity_key TEXT NOT NULL,
    to_entity_type TEXT NOT NULL,
    to_entity_key TEXT NOT NULL,
    relation_type TEXT NOT NULL,
    import_run_id BIGINT NOT NULL REFERENCES import_runs(id),
    resolution_status TEXT NOT NULL,
    confidence TEXT,
    evidence JSONB NOT NULL DEFAULT '{}'::jsonb,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (
        source,
        from_entity_type,
        from_entity_key,
        to_entity_type,
        to_entity_key,
        relation_type,
        import_run_id
    )
);

CREATE INDEX IF NOT EXISTS entity_links_from_idx
    ON entity_links (source, from_entity_type, from_entity_key, relation_type);

CREATE INDEX IF NOT EXISTS entity_links_to_idx
    ON entity_links (source, to_entity_type, to_entity_key, relation_type);

CREATE TABLE IF NOT EXISTS evaluation_populations (
    id BIGSERIAL PRIMARY KEY,
    name TEXT NOT NULL,
    version TEXT NOT NULL,
    description TEXT,
    criteria JSONB NOT NULL DEFAULT '{}'::jsonb,
    valid_from DATE,
    valid_to DATE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (name, version)
);

CREATE TABLE IF NOT EXISTS population_members (
    population_id BIGINT NOT NULL REFERENCES evaluation_populations(id),
    source TEXT NOT NULL,
    process_id TEXT NOT NULL,
    inclusion_status TEXT NOT NULL,
    modality_raw TEXT,
    modality_normalized TEXT,
    subtype TEXT,
    publication_date TEXT,
    quality_status TEXT,
    reason TEXT,
    metadata JSONB NOT NULL DEFAULT '{}'::jsonb,
    PRIMARY KEY (population_id, source, process_id),
    FOREIGN KEY (source, process_id)
        REFERENCES processes(source, process_id)
);

CREATE INDEX IF NOT EXISTS population_members_status_idx
    ON population_members (population_id, inclusion_status, modality_normalized);

CREATE TABLE IF NOT EXISTS indicator_definitions (
    indicator_id TEXT NOT NULL,
    version TEXT NOT NULL,
    name TEXT NOT NULL,
    origin TEXT NOT NULL,
    ocp_reference TEXT,
    priority TEXT,
    scope TEXT NOT NULL,
    unit TEXT NOT NULL,
    stage TEXT NOT NULL,
    formula TEXT,
    data_requirements JSONB NOT NULL DEFAULT '{}'::jsonb,
    dependencies JSONB NOT NULL DEFAULT '{}'::jsonb,
    status TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (indicator_id, version)
);

ALTER TABLE analysis_runs
    ADD COLUMN IF NOT EXISTS import_run_id BIGINT REFERENCES import_runs(id),
    ADD COLUMN IF NOT EXISTS population_id BIGINT REFERENCES evaluation_populations(id),
    ADD COLUMN IF NOT EXISTS data_snapshot_hash TEXT,
    ADD COLUMN IF NOT EXISTS code_version TEXT,
    ADD COLUMN IF NOT EXISTS configuration_hash TEXT;

CREATE INDEX IF NOT EXISTS analysis_runs_scope_idx
    ON analysis_runs (source, population_id, created_at DESC);

ALTER TABLE indicator_results
    ADD COLUMN IF NOT EXISTS indicator_version TEXT,
    ADD COLUMN IF NOT EXISTS population_id BIGINT REFERENCES evaluation_populations(id),
    ADD COLUMN IF NOT EXISTS source_process_id TEXT,
    ADD COLUMN IF NOT EXISTS source_contract_id TEXT,
    ADD COLUMN IF NOT EXISTS unit_key TEXT,
    ADD COLUMN IF NOT EXISTS formula_version TEXT,
    ADD COLUMN IF NOT EXISTS denominator NUMERIC,
    ADD COLUMN IF NOT EXISTS comparison_group JSONB,
    ADD COLUMN IF NOT EXISTS inputs JSONB,
    ADD COLUMN IF NOT EXISTS threshold JSONB,
    ADD COLUMN IF NOT EXISTS limitations JSONB;

CREATE INDEX IF NOT EXISTS indicator_results_process_idx
    ON indicator_results (source_process_id, indicator_id, status);

CREATE INDEX IF NOT EXISTS indicator_results_contract_idx
    ON indicator_results (source_contract_id, indicator_id, status);

CREATE INDEX IF NOT EXISTS indicator_results_indicator_idx
    ON indicator_results (indicator_id, indicator_version, status);

ALTER TABLE evidence_citations
    ADD COLUMN IF NOT EXISTS document_source TEXT,
    ADD COLUMN IF NOT EXISTS page_start_number INTEGER,
    ADD COLUMN IF NOT EXISTS page_end_number INTEGER;

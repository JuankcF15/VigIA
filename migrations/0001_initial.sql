CREATE TABLE import_runs (
    id BIGSERIAL PRIMARY KEY,
    source TEXT NOT NULL,
    requested_process_id TEXT,
    status TEXT NOT NULL,
    requested_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    completed_at TIMESTAMPTZ,
    error_message TEXT
);

CREATE INDEX import_runs_process_idx
    ON import_runs (source, requested_process_id, requested_at DESC);

CREATE TABLE raw_records (
    id BIGSERIAL PRIMARY KEY,
    import_run_id BIGINT NOT NULL REFERENCES import_runs(id),
    source TEXT NOT NULL,
    dataset_id TEXT NOT NULL,
    record_key TEXT NOT NULL,
    content_hash TEXT NOT NULL,
    payload JSONB NOT NULL,
    fetched_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (import_run_id, dataset_id, record_key, content_hash)
);

CREATE INDEX raw_records_lookup_idx
    ON raw_records (source, dataset_id, record_key, fetched_at DESC);

CREATE TABLE normalized_records (
    source TEXT NOT NULL,
    entity_type TEXT NOT NULL,
    entity_key TEXT NOT NULL,
    process_id TEXT,
    contract_id TEXT,
    import_run_id BIGINT NOT NULL REFERENCES import_runs(id),
    raw_record_id BIGINT NOT NULL REFERENCES raw_records(id),
    content_hash TEXT NOT NULL,
    payload JSONB NOT NULL,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (source, entity_type, entity_key)
);

CREATE INDEX normalized_records_process_idx
    ON normalized_records (source, process_id, entity_type);

CREATE INDEX normalized_records_contract_idx
    ON normalized_records (source, contract_id, entity_type);

CREATE TABLE processes (
    source TEXT NOT NULL,
    process_id TEXT NOT NULL,
    portfolio_id TEXT,
    ocid TEXT,
    raw_record_id BIGINT REFERENCES raw_records(id),
    normalized_payload JSONB NOT NULL,
    first_seen_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    last_seen_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (source, process_id)
);

CREATE INDEX processes_ocid_idx ON processes (ocid);
CREATE INDEX processes_portfolio_idx ON processes (source, portfolio_id);

CREATE TABLE ocds_releases (
    source TEXT NOT NULL,
    ocid TEXT NOT NULL,
    release_id TEXT NOT NULL,
    import_run_id BIGINT NOT NULL REFERENCES import_runs(id),
    source_hash TEXT,
    payload JSONB NOT NULL,
    published_date TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (source, release_id),
    UNIQUE (source, ocid, release_id)
);

CREATE INDEX ocds_releases_ocid_idx
    ON ocds_releases (source, ocid, published_date DESC);

CREATE TABLE quality_reports (
    id BIGSERIAL PRIMARY KEY,
    import_run_id BIGINT NOT NULL REFERENCES import_runs(id),
    dataset_id TEXT NOT NULL,
    payload JSONB NOT NULL
);

CREATE TABLE quality_records (
    id BIGSERIAL PRIMARY KEY,
    import_run_id BIGINT NOT NULL REFERENCES import_runs(id),
    dataset_id TEXT NOT NULL,
    row_index BIGINT NOT NULL,
    disposition TEXT NOT NULL,
    payload JSONB NOT NULL
);

CREATE TABLE import_rejections (
    id BIGSERIAL PRIMARY KEY,
    import_run_id BIGINT NOT NULL REFERENCES import_runs(id),
    row_index BIGINT NOT NULL,
    error_message TEXT NOT NULL
);

CREATE TABLE documents (
    source TEXT NOT NULL,
    document_id TEXT NOT NULL,
    process_id TEXT,
    contract_id TEXT,
    source_url TEXT,
    local_uri TEXT,
    mime_type TEXT,
    sha256 TEXT,
    extraction_status TEXT,
    metadata JSONB NOT NULL DEFAULT '{}'::jsonb,
    first_seen_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    last_seen_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (source, document_id)
);

CREATE TABLE analysis_runs (
    id BIGSERIAL PRIMARY KEY,
    source TEXT NOT NULL,
    ocid TEXT,
    release_id TEXT,
    engine TEXT NOT NULL,
    engine_version TEXT,
    status TEXT NOT NULL,
    parameters JSONB NOT NULL DEFAULT '{}'::jsonb,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE indicator_results (
    id BIGSERIAL PRIMARY KEY,
    analysis_run_id BIGINT NOT NULL REFERENCES analysis_runs(id),
    indicator_id TEXT NOT NULL,
    status TEXT NOT NULL,
    result JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE evidence_citations (
    id BIGSERIAL PRIMARY KEY,
    indicator_result_id BIGINT NOT NULL REFERENCES indicator_results(id),
    document_id TEXT,
    page_start TEXT,
    page_end TEXT,
    fragment TEXT,
    citation JSONB NOT NULL DEFAULT '{}'::jsonb
);

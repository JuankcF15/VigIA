#!/usr/bin/env python3
"""Profile SECOP II public-licitation candidates for the VigIA reference population.

This first phase is intentionally read-only: it discovers the exact modality labels
used by the source and writes a candidate manifest. It does not create the final
100-process population or write to PostgreSQL.
"""

from __future__ import annotations

import argparse
import json
import os
import sys
import unicodedata
from datetime import datetime, timezone
from pathlib import Path
from typing import Any
from urllib.parse import urlencode
from urllib.error import HTTPError
from urllib.request import Request, urlopen

try:
    from .population_common import (
        PUBLICATION_END_TEXT,
        PUBLICATION_START_TEXT,
        population_window_metadata,
        validate_candidates,
    )
except ImportError:  # pragma: no cover - supports direct script execution
    from population_common import (
        PUBLICATION_END_TEXT,
        PUBLICATION_START_TEXT,
        population_window_metadata,
        validate_candidates,
    )

DEFAULT_BASE_URL = "https://www.datos.gov.co"
DEFAULT_DATASET_ID = "p6dx-8zbt"
DEFAULT_OUTPUT = "data/reference-population/licitaciones-publicas-candidates-v2.json"

# Keep only fields needed to identify a process, verify eligibility, select a
# reproducible sample, and resolve relation aliases in the companion datasets.
CANDIDATE_FIELDS = ",".join(
    [
        "id_del_proceso",
        "id_del_portafolio",
        "referencia_del_proceso",
        "modalidad_de_contratacion",
        "tipo_de_contrato",
        "subtipo_de_contrato",
        "entidad",
        "nit_entidad",
        "fase",
        "estado_del_procedimiento",
        "fecha_de_publicacion_del",
        "adjudicado",
    ]
)


def normalize_label(value: str) -> str:
    normalized = unicodedata.normalize("NFKD", value)
    without_accents = "".join(
        character for character in normalized if not unicodedata.combining(character)
    )
    return " ".join(without_accents.lower().split())


def quote_soql(value: str) -> str:
    return "'" + value.replace("'", "''") + "'"


def request_json(base_url: str, dataset_id: str, params: dict[str, str]) -> list[dict[str, Any]]:
    query = urlencode(params)
    url = f"{base_url.rstrip('/')}/resource/{dataset_id}.json?{query}"
    headers = {"Accept": "application/json", "User-Agent": "VigIA-population-profile/1.0"}
    app_token = os.environ.get("SOCRATA_APP_TOKEN")
    if app_token:
        headers["X-App-Token"] = app_token

    request = Request(url, headers=headers)
    try:
        with urlopen(request, timeout=60) as response:
            payload = json.load(response)
    except HTTPError as error:  # pragma: no cover - exercised against the remote API
        details = error.read().decode("utf-8", errors="replace").strip()
        raise RuntimeError(
            f"Socrata request failed ({error.code}) for {url}: {details or error.reason}"
        ) from error
    except Exception as error:  # pragma: no cover - exercised against the remote API
        raise RuntimeError(f"Socrata request failed: {url}: {error}") from error

    if not isinstance(payload, list):
        raise RuntimeError(f"Socrata returned an unexpected payload for {url}")
    return payload


def profile_modalities(base_url: str, dataset_id: str) -> list[dict[str, Any]]:
    return request_json(
        base_url,
        dataset_id,
        {
            "$select": "modalidad_de_contratacion, count(*) as total",
            "$where": (
                "modalidad_de_contratacion IS NOT NULL AND "
                f"fecha_de_publicacion_del >= {quote_soql(PUBLICATION_START_TEXT)} AND "
                f"fecha_de_publicacion_del < {quote_soql(PUBLICATION_END_TEXT)}"
            ),
            "$group": "modalidad_de_contratacion",
            "$order": "total DESC",
            "$limit": "50000",
        },
    )


def public_licitation_labels(profile: list[dict[str, Any]]) -> list[str]:
    labels = {
        row.get("modalidad_de_contratacion", "").strip()
        for row in profile
        if row.get("modalidad_de_contratacion")
        and "licitacion publica" in normalize_label(row["modalidad_de_contratacion"])
    }
    return sorted(labels, key=normalize_label)


def build_candidate_where(labels: list[str]) -> str:
    modality_where = " OR ".join(
        f"modalidad_de_contratacion = {quote_soql(label)}" for label in labels
    )
    return (
        f"({modality_where}) AND "
        f"fecha_de_publicacion_del >= {quote_soql(PUBLICATION_START_TEXT)} AND "
        f"fecha_de_publicacion_del < {quote_soql(PUBLICATION_END_TEXT)}"
    )


def fetch_candidates(
    base_url: str,
    dataset_id: str,
    labels: list[str],
    candidate_limit: int,
) -> list[dict[str, Any]]:
    if not labels:
        return []

    return request_json(
        base_url,
        dataset_id,
        {
            "$select": CANDIDATE_FIELDS,
            "$where": build_candidate_where(labels),
            "$order": "fecha_de_publicacion_del DESC, id_del_proceso ASC",
            "$limit": str(candidate_limit),
        },
    )


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser(
        description="Profile SECOP II Licitación Pública candidates for VigIA."
    )
    parser.add_argument("--base-url", default=os.getenv("SOCRATA_BASE_URL", DEFAULT_BASE_URL))
    parser.add_argument("--dataset", default=os.getenv("SECOP_PROCESSES_DATASET_ID", DEFAULT_DATASET_ID))
    parser.add_argument(
        "--candidate-limit",
        type=int,
        default=50000,
        help="Maximum filtered candidates to retrieve; 50000 avoids truncating the 2024-2025 population.",
    )
    parser.add_argument("--output", type=Path, default=Path(DEFAULT_OUTPUT))
    return parser.parse_args()


def main() -> int:
    args = parse_args()
    if args.candidate_limit < 100:
        print("--candidate-limit must be at least 100", file=sys.stderr)
        return 2

    profile = profile_modalities(args.base_url, args.dataset)
    labels = public_licitation_labels(profile)
    candidates = fetch_candidates(args.base_url, args.dataset, labels, args.candidate_limit)
    validate_candidates(candidates)

    manifest = {
        "schema_version": "population-profile-v2",
        "generated_at": datetime.now(timezone.utc).isoformat(),
        "source": {
            "base_url": args.base_url,
            "dataset_id": args.dataset,
        },
        "selection_rule": {
            "field": "modalidad_de_contratacion",
            "normalization": "lowercase, accents removed, whitespace collapsed",
            "contains": "licitacion publica",
            "raw_labels": labels,
            "publication_window": population_window_metadata(),
            "ordering": "fecha_de_publicacion_del DESC, id_del_proceso ASC",
            "candidate_fields": CANDIDATE_FIELDS.split(","),
        },
        "modality_profile": profile,
        "candidate_count": len(candidates),
        "candidates": candidates,
        "next_step": "review coverage and select the deterministic 100-process population",
    }

    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(
        json.dumps(manifest, ensure_ascii=False, indent=2) + "\n",
        encoding="utf-8",
    )

    print(f"Modalidad labels found: {len(labels)}")
    for label in labels:
        print(f"  - {label}")
    print(f"Candidates written: {len(candidates)}")
    print(f"Output: {args.output}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

#!/usr/bin/env python3
"""Select a deterministic 100-process reference population.

The selector is intentionally independent of Cardinal. It balances the actual
SECOP II licitation variants and contract types while preferring candidates with
useful relation coverage. It writes a manifest only; it does not persist data.
"""

from __future__ import annotations

import argparse
import json
import math
import sys
from collections import Counter, defaultdict
from datetime import datetime, timezone
from pathlib import Path
from typing import Any

try:
    from .population_common import population_window_metadata, validate_candidates
except ImportError:  # pragma: no cover - supports direct script execution
    from population_common import population_window_metadata, validate_candidates

DEFAULT_CANDIDATES = "data/reference-population/licitaciones-publicas-candidates-v2.json"
DEFAULT_COVERAGE = "data/reference-population/licitaciones-publicas-coverage-v2-selection.json"
DEFAULT_OUTPUT = "data/reference-population/licitaciones-publicas-reference-v2.json"
EXCLUDED_STATUSES = {"borrador", "cancelado", "suspendido", "en aprobación"}
TARGET_SIZE = 100


def modality_group(label: str | None) -> str:
    value = (label or "").lower()
    if "acuerdo marco" in value:
        return "licitacion_publica_acuerdo_marco"
    if "obra publica" in value or "obra pública" in value:
        return "licitacion_publica_obra"
    return "licitacion_publica_general"


def relation_score(row: dict[str, Any]) -> int:
    counts = row.get("relation_counts", {})
    score = 0
    score += 5 if counts.get("bids", 0) > 0 else 0
    score += 4 if counts.get("contracts", 0) > 0 else 0
    score += 5 if counts.get("execution", 0) > 0 else 0
    score += 3 if counts.get("amendments", 0) > 0 else 0
    score += 2 if counts.get("tenderers", 0) > 0 else 0
    score += 1 if counts.get("documents", 0) > 0 else 0
    return score


def normalize_status(value: Any) -> str:
    return str(value or "").strip().lower()


def candidate_to_member(
    candidate: dict[str, Any], coverage: dict[str, Any]
) -> dict[str, Any]:
    """Project a source row into the compact reference-member schema."""
    process_id = str(candidate.get("id_del_proceso") or "").strip()
    relation_counts = coverage.get("relation_counts", {})
    return {
        "process_id": process_id,
        "modality_raw": candidate.get("modalidad_de_contratacion"),
        "modality_group": modality_group(candidate.get("modalidad_de_contratacion")),
        "contract_type": candidate.get("tipo_de_contrato"),
        "contract_subtype": candidate.get("subtipo_de_contrato"),
        "entity": candidate.get("entidad"),
        "nit_entity": candidate.get("nit_entidad"),
        "status": candidate.get("estado_del_procedimiento"),
        "phase": candidate.get("fase"),
        "adjudicated": candidate.get("adjudicado"),
        "publication_date": candidate.get("fecha_de_publicacion_del"),
        "relation_counts": relation_counts,
        "relation_score": relation_score(coverage),
    }


def round_proportional_counts(groups: dict[str, list[dict[str, Any]]], total: int) -> dict[str, int]:
    available = sum(len(rows) for rows in groups.values())
    if available == 0:
        return {key: 0 for key in groups}

    raw = {key: total * len(rows) / available for key, rows in groups.items()}
    quotas = {key: min(len(groups[key]), max(1, math.floor(value))) for key, value in raw.items()}
    while sum(quotas.values()) < total:
        candidates = [
            key for key in groups if quotas[key] < len(groups[key])
        ]
        if not candidates:
            break
        key = max(candidates, key=lambda item: raw[item] - quotas[item])
        quotas[key] += 1
    while sum(quotas.values()) > total:
        candidates = [key for key in groups if quotas[key] > 1]
        if not candidates:
            break
        key = max(candidates, key=lambda item: quotas[item] - raw[item])
        quotas[key] -= 1
    return quotas


def select_diverse(rows: list[dict[str, Any]], target: int) -> list[dict[str, Any]]:
    by_contract_type: dict[str, list[dict[str, Any]]] = defaultdict(list)
    for row in rows:
        by_contract_type[row.get("contract_type") or "No especificado"].append(row)

    for values in by_contract_type.values():
        values.sort(key=lambda item: (-relation_score(item), item["process_id"]))

    selected: list[dict[str, Any]] = []
    while len(selected) < target:
        available = [
            values for values in by_contract_type.values() if values
        ]
        if not available:
            break
        available.sort(key=lambda values: (-relation_score(values[0]), values[0]["process_id"]))
        for values in available:
            if len(selected) >= target:
                break
            selected.append(values.pop(0))
    return selected


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser(description="Select the VigIA reference population.")
    parser.add_argument("--candidates", type=Path, default=Path(DEFAULT_CANDIDATES))
    parser.add_argument(
        "--coverage",
        type=Path,
        default=None,
        help="Optional relation coverage used to prioritize candidates; omit for field-only selection.",
    )
    parser.add_argument("--output", type=Path, default=Path(DEFAULT_OUTPUT))
    parser.add_argument("--size", type=int, default=TARGET_SIZE)
    return parser.parse_args()


def main() -> int:
    args = parse_args()
    if args.size < 1:
        print("--size must be positive", file=sys.stderr)
        return 2

    candidate_manifest = json.loads(args.candidates.read_text(encoding="utf-8"))
    candidates = candidate_manifest.get("candidates", [])
    validate_candidates(candidates)
    coverage_manifest = (
        json.loads(args.coverage.read_text(encoding="utf-8"))
        if args.coverage
        else {}
    )
    coverage_by_id = {
        row["process_id"]: row for row in coverage_manifest.get("coverage", [])
    }

    eligible: list[dict[str, Any]] = []
    excluded_statuses = Counter()
    for candidate in candidates:
        process_id = str(candidate.get("id_del_proceso") or "").strip()
        if not process_id:
            continue
        status = normalize_status(candidate.get("estado_del_procedimiento"))
        if status in EXCLUDED_STATUSES:
            excluded_statuses[status] += 1
            continue

        coverage = coverage_by_id.get(process_id, {"relation_counts": {}})
        eligible.append(candidate_to_member(candidate, coverage))

    if len(eligible) < args.size:
        print(
            f"Only {len(eligible)} eligible candidates are available; {args.size} required.",
            file=sys.stderr,
        )
        return 2

    by_modality: dict[str, list[dict[str, Any]]] = defaultdict(list)
    for row in eligible:
        by_modality[row["modality_group"]].append(row)
    quotas = round_proportional_counts(by_modality, args.size)

    selected: list[dict[str, Any]] = []
    selected_ids: set[str] = set()
    for group, rows in sorted(by_modality.items()):
        group_selected = select_diverse(rows, quotas[group])
        selected.extend(group_selected)
        selected_ids.update(row["process_id"] for row in group_selected)

    if len(selected) < args.size:
        remaining = [row for row in eligible if row["process_id"] not in selected_ids]
        remaining.sort(key=lambda row: (-row["relation_score"], row["process_id"]))
        selected.extend(remaining[: args.size - len(selected)])

    selected = selected[: args.size]
    selected.sort(key=lambda row: row["process_id"])

    relation_coverage_summary = None
    if coverage_by_id:
        relation_coverage_summary = {
            relation: sum(row["relation_counts"].get(relation, 0) > 0 for row in selected)
            for relation in ("bids", "contracts", "execution", "amendments", "documents", "paa")
        }
    summary = {
        "population_size": len(selected),
        "eligible_candidates": len(eligible),
        "excluded_by_status": dict(excluded_statuses),
        "modality_groups": dict(Counter(row["modality_group"] for row in selected)),
        "contract_types": dict(Counter(row["contract_type"] or "No especificado" for row in selected)),
        "relation_coverage_summary": relation_coverage_summary,
        "selection_policy": {
            "excluded_statuses": sorted(EXCLUDED_STATUSES),
            "relation_score": {
                "bids": 5,
                "contracts": 4,
                "execution": 5,
                "amendments": 3,
                "tenderers": 2,
                "documents": 1,
            },
            "selection": (
                "proportional modality groups, round-robin contract types, "
                "deterministic process ID tie-break; relation score is optional "
                "and used only when a coverage manifest is supplied"
            ),
        },
    }

    output = {
        "schema_version": "reference-population-v2",
        "generated_at": datetime.now(timezone.utc).isoformat(),
        "name": "poblacion-referencia-licitaciones-publicas",
        "version": "v2",
        "population_definition": population_window_metadata(),
        "source_candidates": str(args.candidates),
        "source_coverage": str(args.coverage) if args.coverage else None,
        "summary": summary,
        "members": [
            {
                key: value
                for key, value in member.items()
                if key not in {"relation_counts", "relation_score"}
            }
            for member in selected
        ],
    }
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(json.dumps(output, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(json.dumps(summary, ensure_ascii=False, indent=2))
    print(f"Output: {args.output}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

#!/usr/bin/env python3
"""Profile relation coverage for SECOP II licitation candidates.

This script is read-only. It consumes the candidate manifest produced by
profile_reference_population.py, queries related datasets in bounded batches,
and writes coverage metrics used to select the final reference population.
"""

from __future__ import annotations

import argparse
import json
import os
import sys
from concurrent.futures import ThreadPoolExecutor
from collections import Counter, defaultdict
from datetime import datetime, timezone
from pathlib import Path
from typing import Any, Iterable
from urllib.error import HTTPError
from urllib.parse import urlencode
from urllib.request import Request, urlopen

try:
    from .population_common import (
        parse_publication_date,
        population_window_metadata,
        validate_candidates,
    )
except ImportError:  # pragma: no cover - supports direct script execution
    from population_common import (
        parse_publication_date,
        population_window_metadata,
        validate_candidates,
    )

DEFAULT_BASE_URL = "https://www.datos.gov.co"
DEFAULT_CANDIDATES = "data/reference-population/licitaciones-publicas-candidates-v2.json"
DEFAULT_OUTPUT = "data/reference-population/licitaciones-publicas-coverage-v2.json"
DEFAULT_BIDS = ("b28v-edj8", "wi7w-2nvm")
DEFAULT_DOCUMENTS = ("dmgg-8hin", "h4m3-b4e2", "nbae-kzan", "3skv-9na7", "kgcd-kt7i", "f8va-cf4m")
CHUNK_SIZE = 100
DOCUMENT_CHUNK_SIZE = 25


def chunks(values: list[str], size: int = CHUNK_SIZE) -> Iterable[list[str]]:
    for index in range(0, len(values), size):
        yield values[index : index + size]


def quote_soql(value: str) -> str:
    return "'" + value.replace("'", "''") + "'"


def in_clause(field: str, values: list[str]) -> str:
    return f"{field} in ({', '.join(quote_soql(value) for value in values)})"


def request_json(base_url: str, dataset_id: str, params: dict[str, str]) -> list[dict[str, Any]]:
    query = urlencode(params)
    url = f"{base_url.rstrip('/')}/resource/{dataset_id}.json?{query}"
    headers = {"Accept": "application/json", "User-Agent": "VigIA-population-coverage/1.0"}
    app_token = os.environ.get("SOCRATA_APP_TOKEN")
    if app_token:
        headers["X-App-Token"] = app_token

    try:
        with urlopen(Request(url, headers=headers), timeout=60) as response:
            payload = json.load(response)
    except HTTPError as error:  # pragma: no cover - exercised against the remote API
        details = error.read().decode("utf-8", errors="replace").strip()
        raise RuntimeError(
            f"Socrata request failed ({error.code}) for {url}: {details or error.reason}"
        ) from error
    except Exception as error:  # pragma: no cover - exercised against the remote API
        raise RuntimeError(f"Socrata request failed for {url}: {error}") from error

    if not isinstance(payload, list):
        raise RuntimeError(f"Socrata returned an unexpected payload for {url}")
    return payload


def grouped_counts(
    base_url: str,
    dataset_id: str,
    field: str,
    ids: list[str],
) -> dict[str, int]:
    counts: Counter[str] = Counter()
    for batch in chunks(ids):
        rows = request_json(
            base_url,
            dataset_id,
            {
                "$select": f"{field}, count(*) as total",
                "$where": in_clause(field, batch),
                "$group": field,
                "$limit": "50000",
            },
        )
        for row in rows:
            key = row.get(field)
            if key:
                counts[str(key)] += int(row.get("total", 0))
    return dict(counts)


def map_alias_counts(counts: dict[str, int], alias_to_processes: dict[str, set[str]]) -> dict[str, int]:
    mapped: Counter[str] = Counter()
    for alias, count in counts.items():
        for process_id in alias_to_processes.get(alias, set()):
            mapped[process_id] += count
    return dict(mapped)


def contract_rows(
    base_url: str,
    dataset_id: str,
    relation_ids: list[str],
    alias_to_processes: dict[str, set[str]],
) -> tuple[dict[str, int], dict[str, list[str]]]:
    counts: Counter[str] = Counter()
    contract_ids: defaultdict[str, list[str]] = defaultdict(list)
    for batch in chunks(relation_ids):
        rows = request_json(
            base_url,
            dataset_id,
            {
                "$select": "proceso_de_compra,id_contrato",
                "$where": in_clause("proceso_de_compra", batch),
                "$limit": "50000",
            },
        )
        for row in rows:
            process_id = row.get("proceso_de_compra")
            contract_id = row.get("id_contrato")
            if not process_id:
                continue
            for canonical_id in alias_to_processes.get(str(process_id), set()):
                counts[canonical_id] += 1
                if contract_id:
                    contract_ids[canonical_id].append(str(contract_id))
    return dict(counts), dict(contract_ids)


def document_counts(
    base_url: str,
    dataset_ids: tuple[str, ...],
    relation_ids: list[str],
    alias_to_processes: dict[str, set[str]],
) -> dict[str, int]:
    counts: Counter[str] = Counter()
    for dataset_id in dataset_ids:
        for batch in chunks(relation_ids, DOCUMENT_CHUNK_SIZE):
            rows = request_json(
                base_url,
                dataset_id,
                {
                    "$select": "proceso,count(*) as total",
                    "$where": in_clause("proceso", batch),
                    "$group": "proceso",
                    "$limit": "50000",
                },
            )
            for row in rows:
                relation_id = row.get("proceso")
                if relation_id:
                    count = int(row.get("total", 0))
                    for process_id in alias_to_processes.get(str(relation_id), set()):
                        counts[process_id] += count
    return dict(counts)


def paa_counts(
    base_url: str,
    dataset_id: str,
    candidates: list[dict[str, Any]],
) -> dict[str, int]:
    """Count contextual PAA matches using publication-year context and aliases."""
    contexts: defaultdict[tuple[str, int], list[tuple[str, list[str]]]] = defaultdict(list)
    fallback: list[tuple[str, list[str]]] = []

    for candidate in candidates:
        process_id = str(candidate.get("id_del_proceso") or "").strip()
        if not process_id:
            continue
        aliases = [
            str(candidate.get(field) or "").strip()
            for field in ("id_del_proceso", "id_del_portafolio", "referencia_del_proceso")
        ]
        aliases = list(dict.fromkeys(alias for alias in aliases if alias))
        nit = str(candidate.get("nit_entidad") or "").strip()
        year = publication_year(candidate)
        if nit and year is not None and aliases:
            contexts[(nit, year)].append((process_id, aliases))
        elif aliases:
            fallback.append((process_id, aliases))

    matched: defaultdict[str, set[str]] = defaultdict(set)

    def collect(rows: list[dict[str, Any]], aliases_to_processes: dict[str, set[str]]) -> None:
        for row in rows:
            related = str(row.get("procesos_relacionados") or "")
            row_key = str(row.get("identificador_unico") or related)
            for alias, process_ids in aliases_to_processes.items():
                if alias in related:
                    for process_id in process_ids:
                        matched[process_id].add(row_key)

    alias_queries: list[tuple[str, set[str], str, int]] = []
    for (nit, year), process_entries in contexts.items():
        alias_map: defaultdict[str, set[str]] = defaultdict(set)
        for process_id, process_aliases in process_entries:
            for alias in process_aliases:
                alias_map[alias].add(process_id)
        alias_queries.extend(
            (alias, process_ids, nit, year)
            for alias, process_ids in alias_map.items()
        )

    page_size = 50

    def fetch_alias(
        query: tuple[str, set[str], str, int],
    ) -> tuple[dict[str, set[str]], list[dict[str, Any]]]:
        alias, process_ids, nit, year = query
        where = build_paa_alias_where(nit, year, alias)
        count_rows = request_json(
            base_url,
            dataset_id,
            {"$select": "count(*) as total", "$where": where, "$limit": "1"},
        )
        total = int(count_rows[0].get("total", 0)) if count_rows else 0
        rows: list[dict[str, Any]] = []
        for offset in range(0, total, page_size):
            rows.extend(
                request_json(
                    base_url,
                    dataset_id,
                    {
                        "$select": "procesos_relacionados,identificador_unico",
                        "$where": where,
                        "$limit": str(page_size),
                        "$offset": str(offset),
                    },
                )
            )
        return {alias: process_ids}, rows

    # Count the narrow alias predicate first. This avoids downloading huge
    # NIT/year partitions when no selected process is present in their PAA.
    with ThreadPoolExecutor(max_workers=8) as executor:
        for matched_alias_map, rows in executor.map(fetch_alias, alias_queries):
            collect(rows, matched_alias_map)

    fallback_aliases: defaultdict[str, set[str]] = defaultdict(set)
    for process_id, process_aliases in fallback:
        for alias in process_aliases:
            fallback_aliases[alias].add(process_id)
    aliases = list(fallback_aliases)
    for batch in chunks(aliases):
        like_clause = " OR ".join(
            f"procesos_relacionados like '%{value.replace(chr(92), chr(92) * 2).replace(chr(39), chr(39) * 2)}%'"
            for value in batch
        )
        rows = request_json(
            base_url,
            dataset_id,
            {
                "$select": "procesos_relacionados,identificador_unico",
                "$where": f"({like_clause})",
                "$limit": "50000",
            },
        )
        collect(rows, {alias: fallback_aliases[alias] for alias in batch})

    return {process_id: len(keys) for process_id, keys in matched.items()}


def publication_year(candidate: dict[str, Any]) -> int | None:
    """Return the PAA context year from the population date only."""
    publication_date = parse_publication_date(candidate.get("fecha_de_publicacion_del"))
    return publication_date.year if publication_date else None


def build_paa_context_where(nit: str, year: int) -> str:
    return f"nit_entidad = {quote_soql(nit)} AND annio = {year}"


def build_paa_alias_where(nit: str, year: int, alias: str) -> str:
    escaped = alias.replace(chr(92), chr(92) * 2).replace(chr(39), chr(39) * 2)
    return f"{build_paa_context_where(nit, year)} AND procesos_relacionados like '%{escaped}%'"


def parse_ids(raw: str | None, defaults: tuple[str, ...]) -> tuple[str, ...]:
    if not raw:
        return defaults
    return tuple(value.strip() for value in raw.split(",") if value.strip())


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser(description="Profile SECOP II relation coverage.")
    parser.add_argument("--base-url", default=os.getenv("SOCRATA_BASE_URL", DEFAULT_BASE_URL))
    parser.add_argument("--candidates", type=Path, default=Path(DEFAULT_CANDIDATES))
    parser.add_argument(
        "--reference-population",
        type=Path,
        default=None,
        help="Restrict profiling to process_id values from a selected reference-population manifest.",
    )
    parser.add_argument("--output", type=Path, default=Path(DEFAULT_OUTPUT))
    parser.add_argument("--contracts-dataset", default=os.getenv("SECOP_CONTRACTS_DATASET_ID", "jbjy-vk9h"))
    parser.add_argument("--tenderers-dataset", default=os.getenv("SECOP_TENDERERS_DATASET_ID", "hgi6-6wh3"))
    parser.add_argument("--execution-dataset", default=os.getenv("SECOP_EXECUTION_DATASET_ID", "mfmm-jqmq"))
    parser.add_argument("--paa-dataset", default=os.getenv("SECOP_PAA_DATASET_ID", "9sue-ezhx"))
    parser.add_argument("--bids-datasets", default=os.getenv("SECOP_BIDS_DATASET_IDS"))
    parser.add_argument("--documents-datasets", default=os.getenv("SECOP_DOCUMENTS_DATASET_IDS"))
    parser.add_argument("--skip-paa", action="store_true", help="Skip contextual PAA queries during a quick profile.")
    parser.add_argument(
        "--max-candidates",
        type=int,
        default=None,
        help="Profile only the first N candidates while validating the script.",
    )
    return parser.parse_args()


def main() -> int:
    args = parse_args()
    manifest = json.loads(args.candidates.read_text(encoding="utf-8"))
    candidates = manifest.get("candidates", [])
    if args.reference_population:
        population = json.loads(args.reference_population.read_text(encoding="utf-8"))
        selected_ids = {
            str(member.get("process_id"))
            for member in population.get("members", [])
            if member.get("process_id")
        }
        candidates = [
            candidate
            for candidate in candidates
            if str(candidate.get("id_del_proceso")) in selected_ids
        ]
    validate_candidates(candidates)
    if args.max_candidates is not None:
        if args.max_candidates < 1:
            print("--max-candidates must be positive", file=sys.stderr)
            return 2
        candidates = candidates[: args.max_candidates]
    process_ids = [str(row["id_del_proceso"]) for row in candidates if row.get("id_del_proceso")]
    if not process_ids:
        print("The candidate manifest does not contain process IDs.", file=sys.stderr)
        return 2

    alias_to_processes: defaultdict[str, set[str]] = defaultdict(set)
    for candidate in candidates:
        process_id = candidate.get("id_del_proceso")
        if not process_id:
            continue
        for field in ("id_del_proceso", "id_del_portafolio", "referencia_del_proceso"):
            alias = str(candidate.get(field) or "").strip()
            if alias:
                alias_to_processes[alias].add(str(process_id))
    relation_ids = sorted(alias_to_processes)

    bids_datasets = parse_ids(args.bids_datasets, DEFAULT_BIDS)
    documents_datasets = parse_ids(args.documents_datasets, DEFAULT_DOCUMENTS)

    print(f"Profiling {len(process_ids)} candidate processes...")
    contracts, contract_ids = contract_rows(
        args.base_url,
        args.contracts_dataset,
        relation_ids,
        dict(alias_to_processes),
    )
    all_contract_ids = sorted({contract_id for values in contract_ids.values() for contract_id in values})

    relation_counts: dict[str, dict[str, int]] = {
        "contracts": contracts,
        "bids": {},
        "tenderers": grouped_counts(args.base_url, args.tenderers_dataset, "id_procedimiento", process_ids),
        "documents": document_counts(
            args.base_url,
            documents_datasets,
            relation_ids,
            dict(alias_to_processes),
        ),
        "execution": {},
        "amendments": {},
    }

    for dataset_id in bids_datasets:
        counts = grouped_counts(args.base_url, dataset_id, "id_del_proceso_de_compra", relation_ids)
        for process_id, count in map_alias_counts(counts, dict(alias_to_processes)).items():
            relation_counts["bids"][process_id] = relation_counts["bids"].get(process_id, 0) + count

    if all_contract_ids:
        relation_counts["execution"] = grouped_counts(
            args.base_url, args.execution_dataset, "identificadorcontrato", all_contract_ids
        )
        for dataset_id in (os.getenv("SECOP_AMENDMENTS_DATASET_ID", "cb9c-h8sn"), os.getenv("SECOP_MODIFICATIONS_DATASET_ID", "u8cx-r425")):
            counts = grouped_counts(args.base_url, dataset_id, "id_contrato", all_contract_ids)
            for contract_id, count in counts.items():
                relation_counts["amendments"][contract_id] = relation_counts["amendments"].get(contract_id, 0) + count

    paa_by_process = {} if args.skip_paa else paa_counts(args.base_url, args.paa_dataset, candidates)

    coverage = []
    for candidate in candidates:
        process_id = str(candidate.get("id_del_proceso"))
        contracts_for_process = contract_ids.get(process_id, [])
        execution_count = sum(relation_counts["execution"].get(contract_id, 0) for contract_id in contracts_for_process)
        amendments_count = sum(relation_counts["amendments"].get(contract_id, 0) for contract_id in contracts_for_process)
        coverage.append(
            {
                "process_id": process_id,
                "modality_raw": candidate.get("modalidad_de_contratacion"),
                "contract_type": candidate.get("tipo_de_contrato"),
                "publication_date": candidate.get("fecha_de_publicacion_del"),
                "entity": candidate.get("entidad"),
                "nit_entity": candidate.get("nit_entidad"),
                "relation_counts": {
                    "bids": relation_counts["bids"].get(process_id, 0),
                    "tenderers": relation_counts["tenderers"].get(process_id, 0),
                    "contracts": len(contracts_for_process),
                    "execution": execution_count,
                    "amendments": amendments_count,
                    "documents": relation_counts["documents"].get(process_id, 0),
                    "paa": paa_by_process.get(process_id, 0),
                },
            }
        )

    summary = {
        "candidate_count": len(coverage),
        "with_bids": sum(row["relation_counts"]["bids"] > 0 for row in coverage),
        "with_tenderers": sum(row["relation_counts"]["tenderers"] > 0 for row in coverage),
        "with_contracts": sum(row["relation_counts"]["contracts"] > 0 for row in coverage),
        "with_execution": sum(row["relation_counts"]["execution"] > 0 for row in coverage),
        "with_amendments": sum(row["relation_counts"]["amendments"] > 0 for row in coverage),
        "with_documents": sum(row["relation_counts"]["documents"] > 0 for row in coverage),
        "with_paa": sum(row["relation_counts"]["paa"] > 0 for row in coverage),
    }

    output = {
        "schema_version": "population-coverage-v2",
        "generated_at": datetime.now(timezone.utc).isoformat(),
        "candidate_manifest": str(args.candidates),
        "reference_population": str(args.reference_population) if args.reference_population else None,
        "population_definition": population_window_metadata(),
        "datasets": {
            "contracts": args.contracts_dataset,
            "bids": bids_datasets,
            "tenderers": args.tenderers_dataset,
            "execution": args.execution_dataset,
            "amendments": (os.getenv("SECOP_AMENDMENTS_DATASET_ID", "cb9c-h8sn"), os.getenv("SECOP_MODIFICATIONS_DATASET_ID", "u8cx-r425")),
            "documents": documents_datasets,
            "paa": None if args.skip_paa else args.paa_dataset,
        },
        "summary": summary,
        "coverage": coverage,
    }
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(json.dumps(output, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")

    print(json.dumps(summary, ensure_ascii=False, indent=2))
    print(f"Output: {args.output}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

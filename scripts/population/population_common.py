"""Shared contract for the reproducible SECOP reference population."""

from __future__ import annotations

from datetime import datetime, timezone
from typing import Any

PUBLICATION_START = datetime(2024, 1, 1)
PUBLICATION_END = datetime(2026, 1, 1)
PUBLICATION_START_TEXT = "2024-01-01T00:00:00"
PUBLICATION_END_TEXT = "2026-01-01T00:00:00"


def parse_publication_date(value: Any) -> datetime | None:
    """Parse an SECOP ISO date, returning None for a missing value."""
    if value is None or not str(value).strip():
        return None
    raw = str(value).strip()
    try:
        parsed = datetime.fromisoformat(raw.replace("Z", "+00:00"))
    except ValueError as error:
        raise ValueError(f"invalid fecha_de_publicacion_del: {raw!r}") from error
    if parsed.tzinfo is not None:
        parsed = parsed.astimezone(timezone.utc).replace(tzinfo=None)
    return parsed


def is_in_publication_window(value: Any) -> bool:
    parsed = parse_publication_date(value)
    return parsed is not None and PUBLICATION_START <= parsed < PUBLICATION_END


def validate_candidates(candidates: list[dict[str, Any]]) -> list[dict[str, Any]]:
    """Fail closed when the source violates the population date contract."""
    errors: list[str] = []
    seen_ids: set[str] = set()
    for index, candidate in enumerate(candidates):
        process_id = str(candidate.get("id_del_proceso") or "").strip()
        if not process_id:
            errors.append(f"row {index}: missing id_del_proceso")
            continue
        if process_id in seen_ids:
            errors.append(f"row {index}: duplicate id_del_proceso {process_id!r}")
        seen_ids.add(process_id)
        try:
            publication_date = parse_publication_date(candidate.get("fecha_de_publicacion_del"))
        except ValueError as error:
            errors.append(f"row {index} ({process_id}): {error}")
            continue
        if publication_date is None:
            errors.append(f"row {index} ({process_id}): missing fecha_de_publicacion_del")
        elif not PUBLICATION_START <= publication_date < PUBLICATION_END:
            errors.append(
                f"row {index} ({process_id}): publication date outside window "
                f"{publication_date.isoformat()}"
            )
    if errors:
        preview = "; ".join(errors[:5])
        suffix = "" if len(errors) <= 5 else f"; ... ({len(errors)} errors total)"
        raise ValueError(f"candidate population validation failed: {preview}{suffix}")
    return candidates


def population_window_metadata() -> dict[str, str]:
    return {
        "field": "fecha_de_publicacion_del",
        "start_inclusive": PUBLICATION_START_TEXT,
        "end_exclusive": PUBLICATION_END_TEXT,
        "description": (
            "Procesos publicados desde el 1 de enero de 2024 hasta el 31 de diciembre de 2025"
        ),
    }

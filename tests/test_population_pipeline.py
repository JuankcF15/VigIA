import unittest

from scripts.population.population_common import (
    PUBLICATION_END,
    PUBLICATION_START,
    is_in_publication_window,
    validate_candidates,
)
from scripts.population.profile_reference_population import build_candidate_where
from scripts.population.profile_relation_coverage import (
    build_paa_alias_where,
    build_paa_context_where,
    publication_year,
)
from scripts.population.select_reference_population import candidate_to_member


class PublicationWindowTests(unittest.TestCase):
    def test_window_is_inclusive_at_start_and_exclusive_at_end(self):
        self.assertTrue(is_in_publication_window("2024-01-01T00:00:00"))
        self.assertTrue(is_in_publication_window("2025-12-31T23:59:59.999"))
        self.assertFalse(is_in_publication_window("2023-12-31T23:59:59"))
        self.assertFalse(is_in_publication_window("2026-01-01T00:00:00"))

    def test_window_constants_are_the_declared_boundaries(self):
        self.assertEqual(PUBLICATION_START.isoformat(), "2024-01-01T00:00:00")
        self.assertEqual(PUBLICATION_END.isoformat(), "2026-01-01T00:00:00")

    def test_validation_rejects_missing_publication_even_when_reception_exists(self):
        candidate = {
            "id_del_proceso": "CO1.REQ.TEST",
            "fecha_de_recepcion_de": "2025-12-31T23:59:59",
        }
        with self.assertRaises(ValueError):
            validate_candidates([candidate])

    def test_validation_rejects_publication_outside_window(self):
        candidate = {
            "id_del_proceso": "CO1.REQ.TEST",
            "fecha_de_publicacion_del": "2026-01-01T00:00:00",
        }
        with self.assertRaises(ValueError):
            validate_candidates([candidate])

    def test_reception_date_does_not_change_membership(self):
        candidates = [
            {
                "id_del_proceso": "CO1.REQ.TEST",
                "fecha_de_publicacion_del": "2024-01-02T00:00:00",
                "fecha_de_recepcion_de": "2026-12-31T00:00:00",
            }
        ]
        self.assertEqual(validate_candidates(candidates), candidates)


class PopulationScriptContractTests(unittest.TestCase):
    def test_candidate_query_contains_exclusive_publication_window(self):
        query = build_candidate_where(["Licitación pública"])
        self.assertIn("fecha_de_publicacion_del >= '2024-01-01T00:00:00'", query)
        self.assertIn("fecha_de_publicacion_del < '2026-01-01T00:00:00'", query)
        self.assertNotIn("fecha_de_recepcion_de", query)

    def test_paa_context_query_uses_indexable_fields(self):
        self.assertEqual(
            build_paa_context_where("900000464", 2025),
            "nit_entidad = '900000464' AND annio = 2025",
        )

    def test_paa_alias_query_narrows_the_context_query(self):
        self.assertEqual(
            build_paa_alias_where("900000464", 2025, "CO1.REQ.TEST"),
            "nit_entidad = '900000464' AND annio = 2025 AND procesos_relacionados like '%CO1.REQ.TEST%'",
        )

    def test_relation_context_uses_publication_date_only(self):
        self.assertEqual(
            publication_year({"fecha_de_recepcion_de": "2025-01-01T00:00:00"}),
            None,
        )
        self.assertEqual(
            publication_year({"fecha_de_publicacion_del": "2025-01-01T00:00:00"}),
            2025,
        )

    def test_reference_member_does_not_fallback_to_other_date(self):
        candidate = {
            "id_del_proceso": "CO1.REQ.TEST",
            "modalidad_de_contratacion": "Licitación pública",
            "fecha_de_recepcion_de": "2025-01-01T00:00:00",
        }
        member = candidate_to_member(candidate, {"relation_counts": {}})
        self.assertIsNone(member["publication_date"])


if __name__ == "__main__":
    unittest.main()

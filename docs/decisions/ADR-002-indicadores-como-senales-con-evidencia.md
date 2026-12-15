# ADR-002: Los indicadores son señales de riesgo, no conclusiones jurídicas

- **Estado:** Aceptada
- **Fecha:** 2026-12-13
- **Ámbito:** análisis de riesgos y presentación de resultados

## Contexto

La guía OCP 2024 define red flags como indicadores que pueden señalar riesgos de irregularidad, corrupción o mala práctica. Un indicador aislado no demuestra corrupción ni responsabilidad jurídica. Además, en SECOP pueden faltar ofertas individuales, fechas, documentos o datos de ejecución.

## Decisión

El sistema presentará los indicadores como **señales explicables y trazables**, nunca como veredictos de corrupción, fraude, colusión o ilegalidad.

Cada resultado deberá conservar:

- Identificador del indicador.
- Estado.
- Fórmula y versión de la regla.
- Valores de entrada.
- Umbral y población de comparación.
- Unidad de análisis.
- Fuente, identificador y fecha de consulta.
- Documento, página y fragmento cuando la evidencia sea documental.
- Limitaciones y datos faltantes.

## Estados mínimos

```text
flagged
not_flagged
flagged_preliminary
not_evaluable
not_applicable
quality_issue
```

La ausencia de un campo no equivale a ausencia de cumplimiento ni a señal adversa. Debe generar `not_evaluable` o, cuando corresponda, `quality_issue`.

## Consecuencias

- Los indicadores numéricos serán calculados por reglas deterministas, no por un modelo de lenguaje.
- La IA podrá ayudar a extraer, clasificar, buscar y explicar evidencia documental, pero deberá citar la fuente.
- La interfaz deberá diferenciar entre un indicador calculado, uno preliminar y uno no evaluable.
- Los umbrales estadísticos o jurídicos deberán quedar versionados y justificados.
- Las conclusiones requerirán revisión humana y contexto normativo.

## Ejemplo

Para un proceso cuyo valor adjudicado representa el 99,93142 % del presupuesto estimado, el sistema puede emitir una señal preliminar de R031 si el umbral adoptado lo permite. No puede afirmar que existió direccionamiento sin comparar procesos similares y revisar las ofertas, el informe de evaluación y la normativa aplicable.

## Evidencia

- Guía OCP 2024, definición y metodología de red flags.
- Ley 80 de 1993 y Ley 1150 de 2007, consultadas como marco normativo.
- Ejemplo documentado en `docs/indicators/ejemplo-calculo-release-CO1-BDOS-530647.md`.

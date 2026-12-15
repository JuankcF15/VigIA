# ADR-004: Alcance metodológico inicial del estudio

- **Estado:** Propuesta pendiente de confirmación
- **Fecha:** 2026-12-13
- **Ámbito:** investigación y evaluación del prototipo

## Contexto

El anteproyecto propone estudiar procesos de SECOP II y construir un prototipo de indicadores de riesgo con apoyo de IA. Durante la revisión del evaluador se identificó que deben precisarse población, muestra, variables, exclusiones, fuentes, instrumentos y presupuesto.

## Propuesta registrada

Como alcance inicial de trabajo se propone:

- Geografía: Colombia.
- Fuente principal: SECOP II y sus publicaciones/documentos asociados.
- Periodo: procesos publicados entre el 1 de enero de 2024 y el 31 de diciembre de 2025.
- Unidad principal: proceso de contratación identificado mediante OCID, `notice_uid` o identificador equivalente.
- Unidades relacionadas: comprador, proveedor, mercado, contrato y documento.
- Modalidad inicial: licitación pública, salvo que el asesor apruebe ampliar el universo a otras modalidades.
- Indicadores iniciales: un conjunto P1 de señales estructuradas y documentales definido en `docs/indicators/A1.3-catalogo-priorizado.csv`.
- Estados de resultado: `flagged`, `not_flagged`, `flagged_preliminary`, `not_evaluable`, `not_applicable` y `quality_issue`.

## Pendientes de confirmación

Esta propuesta no debe considerarse una decisión definitiva hasta:

1. Ejecutar la consulta reproducible y registrar el tamaño real de la población.
2. Definir si el estudio será censal o muestral.
3. Determinar el método de selección y tamaño de la muestra.
4. Confirmar con el asesor si se mantiene exclusivamente licitación pública.
5. Confirmar la fecha normativa aplicable a procesos 2024–2025.
6. Completar el presupuesto y la financiación real.

## Motivo de no cerrar aún la decisión

No se deben inventar tamaños de población, muestra, costos ni cobertura documental. Esos valores deben salir de la consulta real a SECOP y de las condiciones efectivas del proyecto.

## Referencias

- `docs/indicators/A1-investigacion-marco-indicadores.md`
- `docs/indicators/A1.2-catalogo-candidato.csv`
- `docs/indicators/A1.3-catalogo-priorizado.csv`
- `docs/data/A2.1-perfil-datos-secop.md`
- `docs/data/A2.1-matriz-indicador-variable.csv`
- `Anteproyecto.docx.md`, sección de población y metodología, cuando esté disponible en este repositorio.

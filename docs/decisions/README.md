# Decisiones del proyecto

Este directorio contiene decisiones importantes que afectan el diseño, la metodología y la trazabilidad del sistema de monitoreo de contratación pública.

## Cómo leerlas

- Cada decisión tiene un identificador estable `ADR-NNN`.
- El campo **Estado** indica si la decisión está aceptada, restringida o pendiente de confirmación.
- Las decisiones metodológicas pendientes no deben tratarse como hechos definitivos hasta contar con evidencia del proyecto o aprobación del asesor.
- Una decisión nueva que cambie una anterior debe crear otro ADR y enlazar el precedente; no se debe borrar el historial.

## Índice

| ADR | Tema | Estado |
|---|---|---|
| [ADR-001](ADR-001-contrato-de-datos-OCDS.md) | OCDS como contrato de datos del motor y adaptadores por fuente | Aceptada |
| [ADR-002](ADR-002-indicadores-como-senales-con-evidencia.md) | Indicadores como señales explicables, no conclusiones jurídicas | Aceptada |
| [ADR-003](ADR-003-documentos-como-evidencia-y-componente-IA.md) | Documentos como evidencia auditable y uso acotado de IA | Aceptada con restricciones |
| [ADR-004](ADR-004-alcance-metodologico-inicial.md) | Delimitación inicial, población, muestra y modalidad | Propuesta pendiente de confirmación |
| [ADR-005](ADR-005-cardinal-como-motor-especializado.md) | Cardinal como motor especializado detrás de un adaptador | Aceptada |
| [ADR-006](ADR-006-adopcion-selectiva-de-extensiones-ocds.md) | Adopción selectiva de extensiones OCDS según cobertura y caso de uso | Aceptada con restricciones |
| [ADR-007](ADR-007-formato-ocds-y-evidencia-documental.md) | Formato OCDS v0.1 y evidencia documental separada | Aceptada para prototipo |
| [ADR-008](ADR-008-evaluacion-ocdskit.md) | Uso selectivo de OCDS Kit fuera del runtime Rust | Aceptada para prototipo |
| [ADR-009](ADR-009-validacion-con-lib-cove-ocds.md) | Validación OCDS con lib-cove-ocds | Aceptada para CI; producción pendiente |
| [ADR-010](ADR-010-politicas-configurables-de-calidad.md) | Políticas configurables de calidad para datos incompletos | Propuesta para implementación futura |

## Relación con arquitectura

Los ADR registran el **porqué** de las decisiones. Los diseños técnicos detallados, contratos de componentes y diagramas deben documentarse en `docs/architecture/` cuando el sistema tenga una implementación que revisar. Por ahora, `ADR-001`, `ADR-003`, `ADR-005`, `ADR-006` y `ADR-007` son las referencias principales para esa futura documentación.

## Convención mínima para nuevos ADR

1. Usar el siguiente identificador disponible.
2. Incluir estado, fecha y ámbito.
3. Describir contexto, decisión, alternativas descartadas y consecuencias.
4. Registrar reglas derivadas cuando la decisión imponga requisitos implementables.
5. Incluir evidencia o referencias verificables.
6. Si la decisión es provisional, enumerar las condiciones necesarias para aceptarla o reemplazarla.

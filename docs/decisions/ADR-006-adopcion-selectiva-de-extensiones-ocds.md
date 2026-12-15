# ADR-006: Adopción selectiva de extensiones OCDS según cobertura y caso de uso

- **Estado:** Aceptada con restricciones
- **Fecha:** 2026-12-13
- **Ámbito:** contrato OCDS, normalización SECOP y cobertura de indicadores

## Contexto

El ecosistema `open-contracting-extensions` mantiene extensiones que amplían el esquema OCDS para representar datos como ofertas individuales, lotes, preguntas, criterios, base legal, documentos, modificaciones y cierre contractual.

El alcance de VigIA combina datos estructurados de SECOP II, documentos y señales de riesgo. Algunas señales de Cardinal dependen de datos que no siempre están en el núcleo OCDS, especialmente ofertas individuales. Otros indicadores priorizados por VigIA requieren información documental, legal o histórica que tampoco debe forzarse dentro del mismo modelo.

Las extensiones OCDS son contratos de publicación y documentación de datos; no son dependencias de Rust ni motores de indicadores. Una extensión debe usarse cuando describe datos reales y estables de la fuente, no solo para llenar campos que una regla quisiera tener.

## Decisión

VigIA adoptará extensiones OCDS existentes de forma **selectiva, versionada y condicionada a la cobertura real de SECOP**. No se implementarán todas las extensiones de la organización ni se creará una extensión colombiana en la primera fase.

El normalizador deberá:

1. mapear primero al núcleo OCDS;
2. consultar el catálogo de extensiones existentes antes de definir campos nuevos;
3. incluir una extensión solo cuando existan datos que cumplan su semántica;
4. declarar las extensiones utilizadas en el arreglo `extensions` del paquete OCDS;
5. validar el resultado contra el esquema OCDS y las extensiones declaradas;
6. conservar los campos originales y su provenance cuando el mapeo sea parcial;
7. exponer capacidades y cobertura antes de ejecutar indicadores.

Las extensiones prioritarias para investigar e integrar son:

| Prioridad | Extensión | Uso en VigIA |
|---|---|---|
| P0 | Bids and expressions of interest | Ofertas individuales, estados, valores y oferentes para Cardinal y señales de competencia |
| P0/P1 | Lots | Separación por lote, categoría y unidad comparable |
| P1 | Documentation details | Metadatos y referencias adicionales de documentos |
| P1 | Enquiries | Preguntas, observaciones y respuestas; relacionado con R020 |
| P1 | Legal basis y procurement method rationale | Causal y justificación de modalidad; relacionado con R010, R013, R049, R054 y R055 |
| P1 | Selection criteria, exclusion grounds y other requirements | Requisitos y criterios; relacionado con R006, R007, R021, R037 y R056 |
| P1 | Unstructured changes y amendment rationale | Modificaciones y sus razones; relacionado con R054 y R055 |
| P1 | Contract completion | Valor final y cierre contractual; relacionado con R059 y futuros indicadores de ejecución |
| Futura | Beneficial owners | Relaciones de propiedad y conflictos, sujeto a cobertura y base legal suficiente |

La extensión `ocds_bid_extension` es la prioridad técnica principal para la integración con Cardinal. El adaptador deberá comprobar que las ofertas se encuentran en rutas, estados y estructuras compatibles con Cardinal; declarar la extensión no garantiza que todos los indicadores sean evaluables.

## Reglas derivadas

- La ausencia de una extensión o de sus campos no debe interpretarse como ausencia de un hecho; debe producir una capacidad limitada o `not_evaluable` cuando afecte a un indicador.
- `numberOfTenderers` no se tratará automáticamente como equivalente a ofertas individuales válidas.
- Los lotes deben preservarse cuando el proceso, la oferta, el award o el contrato estén relacionados con un lote concreto.
- Las extensiones de documentos describen datos publicados; la evidencia auditable de VigIA seguirá teniendo un modelo propio con hash, página, cita, fecha de extracción y provenance.
- Los resultados derivados de VigIA —flags, umbrales, scores, explicaciones y conclusiones de revisión— no se agregarán al release OCDS como si fueran datos publicados por la entidad.
- Los resultados derivados se almacenarán en el contrato de análisis de VigIA, separado del dato OCDS de entrada.
- Los perfiles de la Unión Europea, eForms, PPP y otras extensiones sectoriales no se incluirán salvo que el alcance del proyecto lo requiera explícitamente.
- Los campos específicos de SECOP que no tengan correspondencia en OCDS o en una extensión existente se conservarán inicialmente en provenance, sidecar o almacenamiento raw.
- Una extensión local colombiana solo se propondrá después de un inventario de brechas que demuestre que el campo es estable, reusable, publicable y no pertenece únicamente al análisis interno.

## Alternativas descartadas

### Usar únicamente OCDS core

Se descarta porque se perderían ofertas individuales, lotes, preguntas, criterios, modificaciones y otros datos necesarios para varios indicadores priorizados.

### Incluir todas las extensiones disponibles

Se descarta porque produciría paquetes difíciles de validar, aumentaría la superficie semántica sin evidencia de cobertura y mezclaría dominios no pertinentes para SECOP II.

### Crear inmediatamente una extensión SECOP/VigIA

Se descarta porque todavía no se ha completado el inventario de campos que no pueden mapearse al núcleo OCDS o a extensiones existentes. Además, los resultados de riesgo de VigIA son datos derivados y no deben confundirse con datos de publicación OCDS.

### Guardar todos los campos SECOP como una extensión genérica

Se descarta porque una extensión no debe ser un contenedor de campos sin semántica estable. Los datos sin mapeo deben conservarse como raw o provenance hasta justificar una extensión.

## Consecuencias

### Positivas

- Se mantiene compatibilidad con OCDS y sus herramientas.
- Cardinal puede recibir los datos de ofertas que necesita sin que VigIA dependa de nombres SECOP.
- La cobertura de cada indicador puede explicarse según las capacidades disponibles.
- Se evita crear prematuramente un esquema local difícil de gobernar.
- La evidencia publicada y el análisis derivado permanecen separados.

### Costes y riesgos

- El normalizador deberá soportar varios esquemas y versiones de extensiones.
- La cobertura real de SECOP debe medirse antes de activar indicadores.
- Las extensiones pueden evolucionar y sus versiones deben quedar registradas.
- Algunos campos de SECOP no tendrán un mapeo directo y requerirán provenance o datasets relacionados.

## Relación con otras decisiones

- `ADR-001` establece OCDS como contrato de entrada y permite extensiones locales o metadata de procedencia; esta decisión restringe esa opción y prioriza reutilizar extensiones existentes antes de crear una nueva.
- `ADR-002` exige que la ausencia de datos produzca un estado explícito y no una bandera negativa.
- `ADR-003` define el tratamiento separado de documentos y evidencia.
- `ADR-005` utiliza estas extensiones, especialmente la de ofertas, como entrada del adaptador de Cardinal.

## Evidencia

- Organización de extensiones: https://github.com/open-contracting-extensions
- Explorador de extensiones: https://extensions.open-contracting.org/en/extensions/
- Guía para usuarios de extensiones: https://extensions.open-contracting.org/en/users/
- Guía OCDS sobre extensiones: https://standard.open-contracting.org/latest/en/guidance/map/extensions/
- Guía de indicadores de VigIA: `docs/indicators/A1-investigacion-marco-indicadores.md`.
- Catálogo priorizado de VigIA: `docs/indicators/A1.3-catalogo-priorizado.csv`.
